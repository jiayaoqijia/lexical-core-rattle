# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `lexical-core`

By Alex Huszagh and its other contributors, under the [MIT](licenses/lexical-core/LICENSE-MIT) or
[Apache-2.0](licenses/lexical-core/LICENSE-APACHE) license, as you choose. Its source is at
[Alexhuszagh/rust-lexical](https://github.com/Alexhuszagh/rust-lexical). Its
[`LICENSE.md`](licenses/lexical-core/LICENSE.md) names code in its other crates under other licenses. None of that code
is here: this port follows only the interface and the behaviour.

| Files | Follow |
|:--|:--|
| `lexical_core/src/lib.rt` | The interface of version 1.0.6: `parse`, `parse_partial`, `write`, `BUFFER_SIZE`, the traits `FromLexical` and `ToLexical`, and the variants of `Error` that the default format gives |
| `lexical_core/src/ints.rt`, `lexical_core/src/floats.rt`, `lexical_core/specs/Lib.antt` | The grammar of numbers in the default format, the errors and their places, as the crate gives them |
| `lexical_core/src/show.rt`, `lexical_core/specs/Lib.antt` | The layout of a written float: when it has an exponent, and how that is spelled |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## fast-float2-rattle

[`fast_float2`](fast_float2) is the library of fast-float2-rattle, at commit `06adf47`, unchanged. It is under the
GNU General Public License, version 3, and follows the Rust crate `fast-float2`, which is under the
[MIT](licenses/fast-float2/LICENSE-MIT) or [Apache-2.0](licenses/fast-float2/LICENSE-APACHE) license.
Its `proofs/Clinger.antt` restates a lemma of Rattle's standard library and is under both the GPL and the Apache
License 2.0, as its header says. `lexical_core/src/scan.rt` and parts of `lexical_core/proofs/Lists.antt`, `Scan.antt` and `Invariants.antt` are
copied from its scanner and proofs, with changes.

## itoa-rattle

[`itoa`](itoa) is the library of itoa-rattle, at commit `f3ce8bd`, unchanged. It is under the GNU General Public
License, version 3, and follows the Rust crate `itoa`, which is under the [MIT](licenses/itoa/LICENSE-MIT) or
[Apache-2.0](licenses/itoa/LICENSE-APACHE) license. `lexical_core/src/digits.rt` and
`lexical_core/proofs/Digits.antt` are copied from its digits and their proofs, with changes, and so is `drop_set` in
`lexical_core/proofs/Lists.antt`.

Those digits come from Rattle's library, copyright 2026 Anthropic PBC, under [Apache-2.0](licenses/rattle/LICENSE),
which adapted them from Rust's standard library, under [MIT](licenses/rust/LICENSE-MIT) or
[Apache-2.0](licenses/rust/LICENSE-APACHE). So `lexical_core/src/digits.rt` is under both the GNU General Public
License, version 3, and the Apache License 2.0, as its first lines say.

## Rattle's standard library

The value of a read float is that of Rattle's standard library: `float_of` in
`rattle/library/core/specs/Numbers/FloatText.antt`, which `f64::from_str` is proved to give. The digits of a written
float are its `digits_of`, in `rattle/library/core/specs/Numbers/FloatDigits.antt`, which
`core::str::print_float::f64_digits` and `f32_digits` are proved to give. This port calls them, and its definitions use
them, with `of_integer`, `of_natural`, `digit` and `last_digits` of the same library. These are under the Apache
License 2.0.

## The rest

The rest of `lexical_core/specs` and `lexical_core/proofs`, and the example, the tests and the benchmarks, were written
for this port.

`tests/vector_test/src/cases.rs` has xorshift64 by George Marsaglia, and `bench/src/times.rs` a linear congruential
generator with the constants of Donald Knuth's MMIX. Both are in the public domain. Some of the known hard cases in
`cases.rs` are numbers that are well known from the literature on float parsing, which are facts and not anyone's text.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
