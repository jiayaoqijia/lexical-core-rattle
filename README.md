<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">lexical-core-rattle</h1>

<p align="center">
  <strong>Numbers to and from decimal text, proved</strong>
  <br />
  The Rust crate <a href="https://github.com/Alexhuszagh/rust-lexical"><code>lexical-core</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20lexical--core%201.0.6-102%2C680%20cases-blue" alt="tested against lexical-core 1.0.6: 102,680 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/Alexhuszagh/rust-lexical"><img src="https://img.shields.io/badge/port%20of-lexical--core-dea584?logo=rust&amp;logoColor=white" alt="port of: lexical-core" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!IMPORTANT]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody
> has audited this code for security.
>
> `parse`, `parse_partial` and `write` are proved for the ten integer types up to 64 bits and for `f64` and `f32`:
> which bytes are read, which number or error they give, and which text a number has. Only decimal text in the
> crate's default format is covered, with none of its options, and `write` puts the text in a buffer of this
> library's own type. That the grammar is the one of the Rust crate is tested only. It is slower than the Rust crate,
> by up to 4.6 times for writing a float.
> The rest is [missing](#what-is-missing).

Reading numbers from text and writing them back is in every format that people read: CSV, JSON, logs and
configuration. It is easy to get a little wrong. An integer can overflow on its last digit, a float has to be rounded
from all of its digits, and an error should say which byte is at fault. Writing a float takes the fewest digits that
read back as it. Here each of these is proved for every input. A parse gives the value of the digits or an error at
the byte where the crate's grammar says, a float is the nearest one, and a written float is the text that Rattle's
standard library defines, its shortest digits laid out as lexical-core lays them out.

```rust
let a = lexical_core::parse::<u8>(b"255");               // Ok(255)
let b = lexical_core::parse::<u8>(b"256");               // Err(Overflow(2)): the digit that is one too many
let c = lexical_core::parse::<i8>(b"-129");              // Err(Underflow(3))
let d = lexical_core::parse_partial::<i64>(b"42 apples"); // Ok((42, 2)): the number, and its length
let e = lexical_core::parse::<f64>(b"1e");               // Err(EmptyExponent(2))
let x = lexical_core::parse::<f64>(b"0.1");              // Ok(0.1), the nearest f64
let mut buffer = lexical_core::Buffer::new();
let t = lexical_core::write(1e10, &mut buffer);          // b"1.0e10"
```

| Claim | Basis |
|:--|:--|
| `parse_partial` of each integer type reads the sign and digits that the grammar says, and gives their value, or `Overflow` or `Underflow` at the first digit that is too many, or `Empty` | **Proved** |
| `parse` of each integer type gives the value of the whole text, or that error, or `InvalidDigit` at the first byte that isn't part of the number | **Proved** |
| `parse_partial` and `parse` of `f64` and `f32` read the bytes of the grammar, give the float that Rattle's standard library reads from them, and give `Empty`, `EmptyMantissa`, `EmptyExponent` or `InvalidDigit` at the byte that the grammar says | **Proved** |
| `write` of each integer type gives its decimal text | **Proved** |
| `write` of `f64` and `f32` gives the shortest digits that the standard library defines, laid out as `0.00001`, `123.25`, `1.0e10` and `1.25e-6`, and `inf`, `-inf` or `NaN` | **Proved** |
| It gives the same results as the Rust crate in 102,655 of 102,680 cases; in the other 25, the written float has other digits that read back as the same float | **Tested** |
| It takes 1.1 to 4.6 times as long as the Rust crate | **Measured**, on one machine |

The Rust crate is widely used. On 23 December 2026, crates.io counted 193.9 million downloads of it and 75 crates that
depend on it. Among these are `arrow-cast`, `arrow-json`, `arrow2` and `hifitime`.

## Features

- **Integers** `u8`, `u16`, `u32`, `u64`, `usize`, `i8`, `i16`, `i32`, `i64` and `isize`, read and written.
- **Floats** `f64` and `f32`, read with the rounding of Rattle's proved `from_str`, and written with the shortest digits
  of its proved `digits_of`.
- **The errors of the crate**, with the place of the byte where each is found: `Overflow`, `Underflow`,
  `InvalidDigit`, `Empty`, `EmptyMantissa` and `EmptyExponent`.
- **`parse`, `parse_partial` and `write`**, and the traits `FromLexical` and `ToLexical`.
- **No allocation.**

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it:

```bash
git clone https://github.com/jiayaoqijia/lexical-core-rattle.git
cd lexical-core-rattle
```

Check every proof, run the example, and compare with the Rust crate:

```bash
bazel build //...
bazel run //example

# Write what the Rust crate gives for each test case. This needs only Rust.
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/lexical-core.txt

# Compare the proved program with it
bazel run //tests/vector_test -- $PWD/tests/vectors/lexical-core.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs, and those of the two ports that it builds on, take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "lexical_core_rattle")
local_path_override(module_name = "lexical_core_rattle", path = "../lexical-core-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@lexical_core_rattle//lexical_core",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. These are the definitions that
the contracts rest on, from [`lexical_core/specs/Lib.antt`](lexical_core/specs/Lib.antt). A text is the list of its
bytes.

An integer is a sign, `+` or, for a type with negative values, `-`, and then digits. They are read from the left, and
the first digit that takes the value past the limit of the type is the place of the error:

```
read_digits limit value at (b ∷ rest) =
    cond (is_ascii_digit b)
      (cond (leb (value * 10 + (b - 48)) limit) (read_digits limit (value * 10 + (b - 48)) (at + 1) rest) (Err at))
      (Ok value)

scan_int signed most least t =                    -- the size, whether it is negative, and where it ends; or the error
    elim (leb (length t) (int_sign_len signed t)) [
      | true ↦ Err (Empty (int_sign_len signed t))
      | false ↦ elim (read_digits (cond (is_negative signed t) least most) 0 (int_sign_len signed t)
                       (drop (int_sign_len signed t) t)) [
          | Ok v ↦ Ok (v, is_negative signed t, int_sign_len signed t + digits_len (drop (int_sign_len signed t) t))
          | Err j ↦ Err (cond (is_negative signed t) (Underflow j) (Overflow j))
        ]
    ]
```

A float is a sign, then digits with at most one point and at least one digit, then an exponent, which has to have a
digit if an `e` begins it; or `inf`, `infinity` or `nan` in any case. `scan_float` gives where it ends, or the error and
its place. The value is `float_of` of Rattle's standard library, the float that the decimal text stands for, rounded
once to nearest with ties to even:

```
FloatPartial value f t (Ok found) = (scan_float t ≡ Ok found.1) × (float_of f (take found.1 t) ≡ some (value found.0))
FloatPartial _ _ t (Err e) = scan_float t ≡ Err e
```

A float is written from its shortest digits, `digits_of` of the standard library, which is also what Rust's `{}` uses.
`count` is how many digits there are, and `place` is the place of the last one, where 309 is the place of the ones:

```
layout digits place =
    let count = length (of_natural digits) in
    cond (is_plain count place)                  -- an exponent from -5 to 9
      (without_exponent digits place ++ cond (leb place 309) [ 46, 48 ] [])      -- `.0` after a whole number
      (mantissa digits count ++ 101 ∷ exponent_text count place)                 -- `1.25e-6`
```

```mermaid
flowchart LR
    src["<b>lexical_core/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>lexical_core/specs</b><br/>the grammars and layout"] --> rattle
    ports["<b>fast_float2, itoa</b><br/>proved ports"] --> rattle
    std["<b>Rattle's library</b><br/>float_of, digits_of"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>lexical_core/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `parse_partial` of an integer type | `IntPartial`: what `scan_int` gives with the limits of the type, and the value with its sign |
| `parse` of an integer type | `IntWhole`: the same for the whole text, or `InvalidDigit` where the number ends before it |
| `parse_partial` of `f64` and `f32` | `FloatPartial`: what `scan_float` gives, and the float of those bytes |
| `parse` of `f64` and `f32` | `FloatWhole`: the float of the whole text, or the error that `whole_float` gives |
| `write` of an integer type | Its decimal text, `of_integer` of the standard library |
| `write` of `f64` and `f32` | `float_text`: the sign, then `layout` of the digits that `digits_of` gives, or `inf` or `NaN` |

Nothing panics, and every call ends.

One fact joins the two grammars of floats: where `scan_float` finds a float, `float_len` of fast-float2-rattle finds
the same one. That port's `parse_partial` then gives the float, and its error arm can't be taken.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`lexical_core/src`](lexical_core/src), and the definitions above.
- **Rattle's standard library**, whose `float_of` says which float a text is, and whose `digits_of` says which digits a
  float has, with the proofs that `from_str` gives the one and `f64_digits` the other.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's
  [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

That the grammars and the layout are those of the Rust crate is tested, not proved. No theorem here says that a
written float reads back as itself. The proofs say nothing about how long a call takes.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `lexical_core` | 658 | 214 | 833 |

Most of the code is the same impl for each type, written from one template. Most of the proofs are about lists of
bytes: that reading one more digit gives the next value or the error, that the parts of a float are where both
grammars say, and that the pieces written from the end of a buffer make up the layout.

## Design

**Two proved ports do the hard parts.** The value of a float is read by fast-float2-rattle, and integers are written
by itoa-rattle. Both are in this repository, unchanged, in [`fast_float2`](fast_float2) and
[`itoa`](itoa). This library adds the grammars and errors of lexical-core, the reading of integers, and the layout of
floats:

```mermaid
flowchart LR
    t["bytes"] --> scan["scan_int or scan_float:<br/>the grammar, and<br/>the error and its place"]
    scan -- "integer" --> int["the value, with<br/>the limits of the type"]
    scan -- "float" --> ff["fast-float2-rattle:<br/>the float of<br/>those bytes"]
    n["a number"] --> w["itoa-rattle,<br/>or digits_of and<br/>the layout"]
    w --> text["the text"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class scan,ff,w step
    class int,text done
```

A float is written from the last byte to the first, into the end of a buffer of 64 bytes: the exponent, the `e`, the
other digits, the point and the first digit. Each step promises that the bytes from where it starts are its part
followed by what was there, so the parts make up the text.

The Rust crate reads and writes with many fast paths, and in many formats. This port reads a float twice, once to find
its grammar and once in fast-float2-rattle, which takes Clinger's fast path for short floats and the standard
library's parser for the others, and it writes one digit at a time.

## API

| Part | Available |
|:--|:--|
| Functions | `parse::<T>(bytes: &[u8])`, `parse_partial::<T>(bytes: &[u8])`, `write(n, buffer: &mut Buffer) -> &[u8]` |
| Types | `u8` to `u64`, `usize`, `i8` to `i64`, `isize`, `f32`, `f64` |
| `Error` | `Overflow`, `Underflow`, `InvalidDigit`, `Empty`, `EmptyMantissa`, `EmptyExponent`, each with the place of a byte; with `Clone`, `Copy`, `PartialEq`, `Eq` and `Debug` |
| `Buffer`, `BUFFER_SIZE` | Room for the text of any number; `BUFFER_SIZE` is 64, as in the crate |
| Traits | `FromLexical`, `ToLexical` |

### What is missing

- Options and other formats: `parse_with_options`, `write_with_options`, `NumberFormat`, other radixes, and the
  features that select them.
- `u128`, `i128`, `f16` and `bf16`.
- The crate's other errors, which come only with options, and `Display` and `std::error::Error` for `Error`.
- `FormattedSize` and the unchecked functions.

### What is different

- `write` takes a `Buffer` of this library and returns the text, which lies at the end of it. The crate takes any
  `&mut [u8]` of at least `BUFFER_SIZE` bytes and writes from its start.
- A float is written with the digits of Rattle's standard library, which are those of Rust's `{}`. In 25 of the 44,319
  floats of the tests, lexical-core writes other digits that read back as the same float. For 21 `f32`, a shorter text
  lies exactly halfway to the next float and reads back as this one by ties to even, so it is used here, where the
  crate writes one more digit. For 4 `f64`, the last digit is itself halfway, and it is rounded up here and to even by
  the crate.
- Nothing else, as far as the tests go.

## Use it with an AI model

[`skills/lexical-core-rattle`](skills/lexical-core-rattle/SKILL.md) is a skill for Claude Code and other tools that
read [Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/lexical-core-rattle
/plugin install lexical-core-rattle@lexical-core-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/lexical-core-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read the count at the start of each line as a u32, and prove that a line whose count is too large gives Overflow.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`lexical_core/src`](lexical_core/src) | The code, with its contracts |
| [`lexical_core/specs`](lexical_core/specs) | The grammars, the errors and the layout of floats |
| [`lexical_core/proofs`](lexical_core/proofs) | The proofs |
| [`fast_float2`](fast_float2), [`itoa`](itoa) | The two proved ports that this one builds on, unchanged |
| [`example`](example) | The count at the start of a field and the text of a float, with contracts and proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate gives |
| [`tests/vector_test`](tests/vector_test) | The test cases, and the proved program that compares |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The same [source](tests/vector_test/src/cases.rs) is compiled with the Rust crate and with this library. It goes over
102,680 cases and writes a line about each, with what `parse` and `parse_partial` give for all ten integer types, or
for `f64` and `f32`, or what `write` gives. The proved program compares its lines with those of the Rust crate 1.0.6.
Among the cases are:

- 52 odd integer texts, such as `+`, `-0`, `+-1`, `1a2`, `0x10` and `1_000`, and 168 at the limits of each type, with
  signs and zeros in front
- 20,000 random integers with up to 21 digits, signs, zeros in front and tails
- 83 float names and malformed texts, such as `infinit`, `nan(123)`, `1e+`, `.e5`, `-.` and `+i`, and 46 known hard
  cases, such as `2.2250738585072011e-308`
- 20,000 random decimals with up to 8 or 25 digits, and 8,000 followed by a tail such as ` kg`, `e`, `..5` or `-`
- 10,012 integers written as each of the ten types
- 40,000 floats written from random bits, and 4,319 powers of ten and their neighbours, with zeros, infinities and NaNs

The [quickstart](#quickstart) has the commands. The program counts a written float whose digits differ but read back as
the same float apart from a failure, and prints it; there are 25, as [above](#what-is-different).

<details>
<summary><b>Seventeen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- in reading integers, `scan_int`:
  - an overflow at the last digit is missed
  - `+` is no longer a sign
  - `Empty` gives the place before the sign
- in reading floats, `scan_float`:
  - `EmptyExponent` gives the place of the sign after the `e`, not the byte after it
  - `EmptyMantissa` of a point alone gives the place of the point
  - `infinity` takes 7 bytes
- in the parsers:
  - `parse` of `i32` accepts one byte after the number
  - `parse_partial` of `u16` gives one byte too few
  - `parse` of `f64` gives the wrong place for a name followed by more text
  - the generic `parse_partial` gives one byte too many, and the generic `parse` reads only half of the text
- in writing:
  - the generic `write` drops the first byte
  - a float is written without an exponent one place too far
  - the last digits of a number are written one too few, by `put_padded`
  - the count of digits is one short for a power of ten, by `count_digits`
  - a NaN is written `Nan`

Each was refused because a contract was no longer proved, or a proof no longer held at the values that it printed.
Three more were refused too: `Overflow` and `Underflow` swapped, a `+` for a negative exponent, and digits written
one too high. They aren't counted, because they were refused only where a proof had another type. The sources
without the bugs build again.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `lexical-core` 1.0.6, compiled by rustc 1.97 with LTO. Rattle always
assumes a processor with AVX2, and the last column lets rustc assume it too.

| Task | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `parse::<f64>`, up to 8 digits, such as `3141.5` | 44.8 ns | 31.6 ns | 31.6 ns |
| `parse::<f64>`, 16 digits and an exponent | 169.7 ns | 59.6 ns | 60.4 ns |
| `parse::<i64>` | 30.1 ns | 27.2 ns | 26.9 ns |
| `parse::<u32>`, up to 5 digits | 12.2 ns | 10.5 ns | 10.0 ns |
| `write` of an `f64` | 219.4 ns | 47.4 ns | 48.0 ns |
| `write` of a `u64` | 19.0 ns | 9.5 ns | 9.5 ns |

This port is slower in every row. Integers take 1.1 to 2 times as long as in the Rust crate. A short float takes 1.4
times as long: fast-float2-rattle reads it in one pass and takes Clinger's fast path, and the grammar here reads it
once before that. A float with 16 digits and an exponent up to ±299 mostly misses the fast path and goes to the
standard library's proved parser, which takes 2.9 times as long. Writing a float takes 4.6 times as long: the standard
library finds the shortest digits by a proved method that is slower than the crate's, and the text is written one digit
at a time.

Measured on an Intel Xeon at 2.2 GHz that other programs used too. Each number is the least of 75 measurements, 15 in
each of 5 runs, over 4,096 inputs, with the three programs in turn.

`cargo run --release --manifest-path bench/rust/Cargo.toml` and `bazel run //bench` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `lexical-core` there.

### Why does `parse::<u8>(b"-5")` give `InvalidDigit(0)`?

A type without negative values has no `-` sign, so the text begins with a byte that can't be there, as in the Rust
crate. `parse_partial` gives `Ok((0, 0))` for it: no digits, and so no bytes.

### Why is the text at the end of the buffer?

The digits are written from the last to the first, so the text ends where the buffer does, and `write` returns it.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //lexical_core:lexical_core.dev` is faster than a build and
lists the goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/lexical-core-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

lexical-core-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study,
change and share it. If you distribute a program that contains it, that program has to be under a compatible license,
with its source.

The interface, the grammars, the errors and the layout of floats follow
[`lexical-core`](https://github.com/Alexhuszagh/rust-lexical), which is under the MIT or Apache-2.0 license, as you
choose. Its authors have no part in this port. The rounding and the digits of floats are those of Rattle's standard
library. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
