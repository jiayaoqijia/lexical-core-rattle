# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

Only decimal text in the crate's default format is covered, for the integer types up to 64 bits and for `f64` and
`f32`. The crate's options, other formats and radixes, and 128-bit integers aren't part of this library.

## What is proved

**`scan_int` reads an integer by the grammar**, for every text and every type: a `+`, or for a signed type a `+` or a
`-`, and then digits as far as they go. It gives the value of the digits, or `Overflow` or `Underflow` with the place
of the first digit that takes the value past the limit of the type, or `Empty` with the place after the sign. The
definition is in [`lexical_core/specs/Lib.antt`](lexical_core/specs/Lib.antt), and the contract in
[`lexical_core/src/ints.rt`](lexical_core/src/ints.rt).

**`parse_partial` and `parse` of each integer type give that value with its sign**, or the error. `parse` gives
`InvalidDigit` with the place where the number ends, if it ends before the text. For a value of the type, the bounds
of `scan_int` show that the cast to the type keeps it.

**`scan_float` reads a float by the grammar of the crate**: a sign, digits with at most one point and at least one
digit, then an exponent, or `inf`, `infinity` or `nan` in any case. An `e` with no digits after it gives
`EmptyExponent`, and a text without digits `EmptyMantissa` or `Empty`, each with its place. Where it finds a float,
`float_len` of fast-float2-rattle finds the same one, so that port's `parse_partial` gives the float of those bytes:
`float_of` of Rattle's standard library, the nearest to the decimal number, ties to even.

**`parse_partial` and `parse` of `f64` and `f32` give that float**, or the error at the place that the grammar says.

**`write` of each integer type gives its decimal text**, with a `-` for a negative value, from itoa-rattle.

**`write` of `f64` and `f32` gives `float_text`**: a `-` if the sign bit is set, then the shortest digits of the float
that the standard library defines, `digits_of`, laid out without an exponent if the exponent is from -5 to 9 and as
`1.25e-6` otherwise, with `.0` after a whole number. An infinity is `inf` or `-inf`, and a NaN is `NaN`.

**Nothing panics, and every call ends.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Are the grammars, the errors and the layout those of the Rust crate? | 102,655 of 102,680 cases give the same results. The contracts say nothing of the crate |
| Does a written float read back as itself? | That is a property of the standard library's `digits_of`, which this library uses but doesn't restate. The tests read back each written float |
| Are the digits of a float those of the crate? | No. In 25 of 44,319 tested floats the crate writes other digits that read back as the same float |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** They are about 110 lines: the grammars of integers and floats, their errors, and the layout of a
  written float.
- **The standard library's `float_of` and `digits_of`**, and the proofs that `f64::from_str` gives the one and
  `f64_digits` and `f32_digits` the other. The rounding and the shortest digits are proved there, not here.
- **fast-float2-rattle and itoa-rattle**, whose proved contracts this library uses. Both are in this repository, and
  their proofs are checked with it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
