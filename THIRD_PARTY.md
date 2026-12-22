# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `half`

By Kathryn Long and its other contributors, as its `Cargo.toml` says, under the [MIT](licenses/half/LICENSE-MIT) or
[Apache-2.0](licenses/half/LICENSE-APACHE) license, as you choose. Its source is at
[VoidStarKat/half-rs](https://github.com/VoidStarKat/half-rs).

| Files | Follow |
|:--|:--|
| `half/src/binary16.rt`, `bfloat16.rt` | The interface of version 2.7.1: the names, the signatures, the constants and what each function does |
| `half/src/convert.rt` | The way of `f32_to_bf16`, `bf16_to_f32` and the widenings: take the fields out, shift them, and put them together |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## Rattle's standard library

The laws of an order given by tests, in `half/specs/Lib.antt`, follow those that Rattle's library proves for `f32` and
`f64`, in `rattle/library/core/specs/Lemmas/Traits/FloatCmp.antt`, which is under the Apache License 2.0.

## The definition

The rest of `half/specs` was written for this port. It copies no text from elsewhere.

## The random numbers of the tests and benchmarks

`tests/vector_test/src/cases.rs` has xorshift64 by George Marsaglia, and `bench/src/times.rs` a linear congruential
generator with the constants of Donald Knuth's MMIX. Both are in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
