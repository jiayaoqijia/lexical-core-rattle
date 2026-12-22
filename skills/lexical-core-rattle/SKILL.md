---
name: lexical-core-rattle
description: "Use lexical-core-rattle, a proved number parser and writer for Rattle. Use when Rattle code (.rt files) reads an integer or a float from decimal text, as in CSV, JSON, configuration or log fields, and needs the error and the place of the bad byte; writes a number as text; when porting Rust code that uses the `lexical-core` or `lexical` crate; or when a proof has to say which number a text stands for, or which text a number has."
license: GPL-3.0-only
---

# lexical-core-rattle

Reading integers and floats from decimal text, and writing them, with the interface of the Rust crate `lexical-core`.
The functions are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `lexical-core-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/lexical-core-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "lexical_core_rattle")
   local_path_override(module_name = "lexical_core_rattle", path = "../lexical-core-rattle")
   ```

3. Add `"@lexical_core_rattle//lexical_core"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proofs. Copy from it, since every build of the
library checks it.

## Call it

```rattle
let n = lexical_core::parse::<u32>(b"4096");               // Ok(4096)
match lexical_core::parse_partial::<i64>(b"-42 apples") {  // Ok((-42, 3)): the number at the start, and its length
    Ok((v, used)) => {}
    Err(e) => {}                                            // Err(Empty(0)) for "apples"
}
let x = lexical_core::parse::<f64>(b"2.5e-3");              // Ok(0.0025), the nearest f64
let mut buffer = lexical_core::Buffer::new();
let text: &[u8] = lexical_core::write(1.5f64, &mut buffer); // b"1.5"
```

- **Types**: `u8`, `u16`, `u32`, `u64`, `usize`, `i8`, `i16`, `i32`, `i64`, `isize`, `f32`, `f64`. No 128-bit types.
- **Takes `&[u8]`.** Pass `s.as_bytes()` for a `&str`.
- **`write` takes a `Buffer`**, made by `Buffer::new()`, and returns the text, which lies at its end. The Rust crate
  takes a `&mut [u8]` of `BUFFER_SIZE` bytes and writes from its start instead.
- **Integers**: an optional `+`, or `-` for a signed type, then digits. No spaces and no `_`. `parse::<u8>(b"256")` is
  `Err(Overflow(2))`, at the digit that is too many; `parse::<i8>(b"-129")` is `Err(Underflow(3))`; `parse::<u8>(b"-1")`
  is `Err(InvalidDigit(0))`; `parse(b"12x")` is `Err(InvalidDigit(2))`; `parse(b"+")` is `Err(Empty(1))`.
- **Floats**: a sign, digits with at most one `.` and at least one digit, then an optional `e` or `E`, sign and digits.
  Or `inf`, `infinity` or `nan` in any case. `1e` is `Err(EmptyExponent(2))` and `.` is `Err(EmptyMantissa(1))`.
  Rounding is to nearest, ties to even, from all the digits.
- **Written floats** have the fewest digits that read back, with no exponent from `0.00001` to `9999999999.0`, else as
  `1.25e-6` or `1.0e10`. `.0` follows a whole number. Specials are `inf`, `-inf` and `NaN`.
- **Missing**: options and other formats, radixes, `f16`, and the `Display` of `Error`.

## Prove with it

`Rattle.lexical_core.specs` has the definitions; a text is the list of its bytes.

| Word | Meaning |
|:--|:--|
| `scan_int signed most least text` | `Ok (v, negative, n)`: the digits' value `v`, the sign, and the length `n` of the integer at the start; or `Err e` with `Overflow`, `Underflow` or `Empty` and its place. `most` and `least` are the largest value and the largest size of a negative one |
| `scan_float text` | `Ok n`: the length of the float at the start, by the grammar above; or `Err e` |
| `float_of binary64 text` | The float that the whole text stands for, from Rattle's standard library: `some x` or `none` |
| `float_text binary64 bits` | The text that `write` gives for the `f64` with these bits, `f64_bits x` |
| `IntPartial`, `IntWhole`, `FloatPartial`, `FloatWhole` | What `parse_partial` and `parse` promise, in terms of the above |

After a call the fact is the contract of the trait, as in the example: `lexical_core::parse_partial::<u64>(s)` gives
`IntPartial … s.now result`, and a result of `Ok (v, n)` means
`scan_int false 18446744073709551615 18446744073709551615 s.now ≡ Ok (v, false, n)`. `lexical_core::write(n, buffer)`
gives `result.now ≡ text n`, which for an integer is `decimal_text (pos n)`, the standard library's `of_integer`,
and for a float `float_text`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
