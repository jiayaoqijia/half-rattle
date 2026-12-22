# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Each narrowing gives the nearest value, ties to even**, for every `f32` and every `f64`: `from_f32` and `from_f64` of
`f16` and of `bf16`. A value that is at least halfway from the largest finite one to the next power of two gives
infinity, and one that is at most half the least subnormal gives zero, both with the sign of the input. An infinity
stays one, and a NaN stays a NaN with its sign, its first payload bits and the quiet bit. The definition is `Narrows` in
[`half/specs/Lib.antt`](half/specs/Lib.antt), and the contracts are in
[`half/src/binary16.rt`](half/src/binary16.rt), [`bfloat16.rt`](half/src/bfloat16.rt) and
[`convert.rt`](half/src/convert.rt).

**Each widening is exact**: `to_f32` and `to_f64` give the same value, the same infinity, or the same NaN with its
payload and the quiet bit. The definition is `Widens`.

**The comparisons are those of IEEE 754.** `==` holds exactly when neither value is a NaN and both have the same value,
so `-0 == +0`. `partial_cmp` gives `None` exactly when one is a NaN, and otherwise the order of the values. `PartialEq`
and `PartialOrd` have the laws that Rattle's library asks of them. `total_cmp` follows the total order of IEEE 754.

**The tests of a value**, `-` and `copysign` give what the pattern says.

**Nothing panics, and every call ends.** Arithmetic has no precondition either, also when its `f32` result is a NaN.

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
| Is the result of `+`, `-`, `*` or `/` right? | 200,000 random pairs give the same results as the Rust crate. Which NaN comes out isn't compared |
| Does it behave as the Rust crate does? | 1,511,242 cases give the same results, with every `f32`. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** It is about 100 lines: the magnitude of a pattern, rounding to nearest, the narrowings, the
  widenings and the comparisons.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library. The bit patterns of
  `f32` and `f64`, and that a float made from a pattern gives the same pattern back, are from there.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
