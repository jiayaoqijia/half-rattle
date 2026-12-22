<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">half-rattle</h1>

<p align="center">
  <strong>16-bit floats, rounded correctly, proved</strong>
  <br />
  The Rust crate <a href="https://github.com/VoidStarKat/half-rs"><code>half</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20half%202.7.1-1%2C511%2C242%20cases-blue" alt="tested against half 2.7.1: 1,511,242 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/VoidStarKat/half-rs"><img src="https://img.shields.io/badge/port%20of-half-dea584?logo=rust&amp;logoColor=white" alt="port of: half" /></a>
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

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody
> has audited this code for security.
>
> The eight conversions between `f16` or `bf16` and `f32` or `f64`, the comparisons and the tests of a value are
> proved. Arithmetic, which is done in `f32` and rounded, is only tested, and so is the agreement with the Rust crate.
> `Display`, `FromStr`, `serde`, `num-traits`, the slice conversions and some methods are [missing](#what-is-missing).

An `f16` holds a float in 16 bits: 5 bits of exponent and 10 of digits. A `bf16` keeps the 8 bits of exponent of an
`f32` and only 7 of digits. Both halve the memory of an `f32`, which is why machine learning, graphics and file formats
such as TIFF and OpenEXR store values in them. Every value that is stored goes through a conversion that has to round,
and that rounding is easy to get slightly wrong: off by one unit in the last place, in a case that a test rarely meets.
Here it is proved, for every input, that each conversion gives the value that IEEE 754 says: the nearest one, and of two
that are as near, the even one.

```rust
use half::{bf16, f16};

let third = f16::from_f32(1.0 / 3.0);
assert!(third.to_bits() == 0x3555);
assert!(f16::from_f32(65520.0) == f16::INFINITY);      // halfway to the next power of two rounds up
assert!(f16::from_f32(65519.0) == f16::MAX);
assert!(f16::from_f64(1.0 + 1.0 / 2048.0).to_bits() == 0x3C00);  // a tie, to the even pattern
assert!(f16::NAN != f16::NAN);
println!("{}", bf16::from_f32(1.0 / 3.0).to_f32());    // 0.33398438
```

| Claim | Basis |
|:--|:--|
| Each conversion from `f32` or `f64` gives the nearest `f16` or `bf16`, ties to even, for every one of the 2<sup>32</sup> or 2<sup>64</sup> inputs, and each conversion back is exact | **Proved** |
| `==`, `<`, `partial_cmp` and `total_cmp` are those of IEEE 754, and `PartialEq` and `PartialOrd` have their laws | **Proved** |
| It gives the same results as the Rust crate in 1,511,242 cases that cover every `f32`, and for `f64` the nearest value, which an exact reference finds | **Tested** |
| It takes 1.5 to 2.8 times as long as the Rust crate, which uses the processor's own instructions, in most conversions of `f16`, and is as fast or faster in the others | **Measured**, on one machine |

The Rust crate is widely used. On 23 December 2026, crates.io counted 669 million downloads of it and 2,018 crates that
depend on it. Among these are `ciborium`, `tiff`, `arrow` and `js-sys`.

## Features

- **Proved from a definition with whole numbers.** A value is counted in units of the least positive value of its
  format, so the definition has no floats and nothing that rounds.
- **`f16` and `bf16`**, with `from_f32`, `from_f64`, `to_f32`, `to_f64`, `from_bits` and `to_bits`.
- **Rounded once from `f64`**, straight to 16 bits, and not through an `f32`.
- **IEEE comparisons**, where a NaN is equal to nothing and the two zeros are equal, and the total order of `total_cmp`.
- **The tests of a value**, such as `is_nan`, `is_finite` and `is_normal`, the constants, `copysign` and `-`.
- **The interface of the Rust crate**, with the same names.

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
git clone https://github.com/jiayaoqijia/half-rattle.git
cd half-rattle
```

Check every proof, run the example, and compare with the Rust crate:

```bash
bazel build //...
bazel run //example

# Write what the Rust crate gives for each test case. This needs only Rust.
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/half.txt

# Compare the proved program with it
bazel run //tests/vector_test -- $PWD/tests/vectors/half.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take a few minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "half_rattle")
local_path_override(module_name = "half_rattle", path = "../half-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@half_rattle//half",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is the definition that the
contracts rest on, from [`half/specs/Lib.antt`](half/specs/Lib.antt). A pattern without its sign has an exponent field
above `w` bits of digits. Its magnitude is a whole number of units of the format's least positive value:

```
weight w 0 t = t                                     -- the field 0: subnormal, no leading one
weight w (x + 1) t = (2 ^ w + t) * 2 ^ x             -- the field x + 1: a leading one, and the weight 2 ^ x
magnitude w h = weight w (h / 2 ^ w) (h % 2 ^ w)

-- h is the pattern nearest to num / den units, ties to even; `top` is the pattern of infinity
Nearest w top num den h =
    (h ≤ top)
    × (0 < h → den * (magnitude w (h - 1) + magnitude w h) ≤ 2 * num)      -- `×` means "and"
    × (0 < h → den * (magnitude w (h - 1) + magnitude w h) ≡ 2 * num → h % 2 ≡ 0)
    × (h < top → 2 * num ≤ den * (magnitude w h + magnitude w (h + 1)))
    × (h < top → 2 * num ≡ den * (magnitude w h + magnitude w (h + 1)) → h % 2 ≡ 0)
```

So `h` lies no further from the value than halfway to each of its neighbours, and if it is just halfway, it is even.
The pattern of infinity counts as the next value after the largest finite one, which is the rule of IEEE 754 for
overflow. A narrowing keeps the sign, rounds a finite value, and keeps an infinity, and a NaN stays a NaN:

```
Narrows n ws wt c x h =                              -- x has n bits, ws of digits; h has 16, wt of digits
    (h / 2 ^ 15 ≡ x / 2 ^ (n - 1))                   -- the same sign
    × (x % 2 ^ (n - 1) < infinity n ws               -- a finite x: the nearest, with 2 ^ c units of x in one of h
        → Nearest wt (infinity 16 wt) (magnitude ws (x % 2 ^ (n - 1))) (2 ^ c) (h % 2 ^ 15))
    × (infinity n ws ≤ x % 2 ^ (n - 1)               -- infinity or a NaN: its first digits, and the quiet bit
        → h % 2 ^ 15 ≡ infinity 16 wt + bit_or (cond (eqb (x % 2 ^ (n - 1)) (infinity n ws)) 0 (2 ^ (wt - 1)))
                                               (x % 2 ^ ws / 2 ^ (ws - wt)))

F16OfF32 x h = Narrows 32 23 10 125 x h              -- and F16OfF64, BF16OfF32, BF16OfF64
```

`Widens` says the same the other way, where nothing is rounded: the magnitude of the wide pattern is that of the narrow
one times `2 ^ c`. The comparisons are by a key, so that both zeros have the same one, and no NaN has any order.

```mermaid
flowchart LR
    src["<b>half/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>half/specs</b><br/>what a pattern stands for"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>half/proofs</b><br/>answers to the goals"] --> antt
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
| `f16::from_f32`, `f16::from_f64`, `bf16::from_f32`, `bf16::from_f64` | The pattern of `Narrows`: the nearest value, ties to even, with infinity for too large a value; a NaN stays a NaN |
| `to_f32`, `to_f64`, and `From` for `f32` and `f64` | The pattern of `Widens`: the same value; a NaN keeps its sign and payload and is quiet |
| `from_bits`, `to_bits`, the `_const` forms | The pattern, or the same as the function without `_const` |
| `==`, `!=`, `partial_cmp`, `<`, `<=`, `>`, `>=` | The order of the values; a NaN is equal to nothing and below or above nothing, and `-0 == +0` |
| `total_cmp` | The total order of IEEE 754: negative NaNs, negative values, `-0`, `+0`, positive values, positive NaNs |
| `is_nan`, `is_infinite`, `is_finite`, `is_normal`, `is_sign_positive`, `is_sign_negative` | What the pattern says |
| `-`, `copysign` | The pattern with the sign bit changed, or taken from the other value |
| `+`, `-`, `*`, `/` | Only that they end, without a precondition, also when the result is a NaN |

`PartialEq` and `PartialOrd` come with their laws: equality is symmetric and transitive, and the order is a partial
order that matches it. Nothing panics, and every call ends.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: the ones in [`half/src`](half/src), and the definition above.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known. The bit patterns of `f32` and `f64` are those of the standard library.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `half` | 604 | 179 | 2,060 |

The conversions and their proofs were written once and the others made from them by a script, with the widths of the
formats put in. The longest proofs are those of rounding: that the pattern which the shifts give lies within half a unit
of the value, for each binade and for the subnormals.

## Design

**A narrowing works on the fields.** It takes the sign, the exponent and the digits out of the wide pattern, and then:

```mermaid
flowchart LR
    x["pattern of an<br/>f32 or f64"] --> fields["sign, exponent,<br/>digits"]
    fields --> special{"infinity<br/>or NaN?"}
    special -- "yes" --> keep["infinity, or a quiet NaN<br/>with the first digits"]
    special -- "no" --> big{"too large?"}
    big -- "yes" --> inf["infinity"]
    big -- "no" --> small{"below the<br/>normal range?"}
    small -- "yes" --> sub["shift further,<br/>round once"]
    small -- "no" --> normal["shift, round once,<br/>add the exponent"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class fields,special,big,small step
    class keep,inf,sub,normal done
```

The rounding is one function, `shift_round`, which divides by a power of two and rounds to nearest, ties to even. When
the digits round up past the largest, the carry goes into the exponent, and past the largest exponent it gives infinity,
so no step has to treat that case. An `f64` is rounded once, straight from all of its digits.

**A widening** shifts the digits into place. A subnormal `f16` becomes a normal `f32`, so its leading one is found with
`leading_zeros` and moved out.

**Arithmetic** widens both values to `f32`, computes there, and rounds the result once, as the Rust crate does.

## API

| Part | Available |
|:--|:--|
| `f16`, `bf16` | `from_bits`, `to_bits`, `from_f32`, `from_f64`, `to_f32`, `to_f64`, and the same with `_const`; `is_nan`, `is_infinite`, `is_finite`, `is_normal`, `is_sign_positive`, `is_sign_negative`, `copysign`, `total_cmp` |
| Constants | `ZERO`, `NEG_ZERO`, `ONE`, `NEG_ONE`, `INFINITY`, `NEG_INFINITY`, `NAN`, `MAX`, `MIN`, `MIN_POSITIVE`, `MIN_POSITIVE_SUBNORMAL`, `EPSILON` |
| Traits | `Clone`, `Copy`, `PartialEq`, `PartialOrd`, `Neg`, `Add`, `Sub`, `Mul`, `Div`, and `From` for `f32` and `f64` |
| Patterns | `f16_bits_of_f32` and the seven others, and `shift_round`, which the types use |

### What is missing

- `Display`, `Debug`, `FromStr`, `LowerExp` and the other formatting traits.
- `max`, `min`, `clamp`, `signum`, `classify`, `to_le_bytes` and the other byte conversions, the assigning operators,
  `Rem`, `Sum`, `Product`, and `From` of the small integers.
- The mathematical constants such as `PI` and `E`, and `DIGITS` and the other limits.
- The slice conversions of `HalfFloatSliceExt`, the vector conversions, and the features `serde`, `num-traits`,
  `bytemuck`, `zerocopy`, `rkyv` and `rand_distr`.

### What is different

- `from_f64` rounds once, from all the digits of the `f64`, on every processor.
- The fields of `f16` and `bf16` can be read by a contract, as `bits`.

## Use it with an AI model

[`skills/half-rattle`](skills/half-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/half-rattle
/plugin install half-rattle@half-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/half-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Store a list of f32 weights as f16, and prove that each one comes back within half a unit of the f16 format.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`half/src`](half/src) | The code, with its contracts |
| [`half/specs`](half/specs) | The definition |
| [`half/proofs`](half/proofs) | The proofs |
| [`example`](example) | A value stored as an `f16` and read back, with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate gives |
| [`tests/vector_test`](tests/vector_test) | The test cases, and the proved program that compares |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The same [source](tests/vector_test/src/cases.rs) is compiled with the Rust crate and with this library. It goes over
1,511,242 cases and writes a line about each, and the proved program compares its lines with those of the Rust crate
2.7.1. Among the cases are:

- every `f16` and every `bf16`, widened to `f32` and to `f64`, and their tests, `-` and `copysign`
- every one of the 2<sup>32</sup> `f32` values, narrowed to `f16` and to `bf16`, in 65,536 digests of 65,536 results
  each
- for every pair of neighbouring values of `f16` and of `bf16`, the `f64` just halfway between them and the two next to
  it, of both signs, narrowed, and 200,000 random `f64` values for each format, most of them in its range
- all pairs of 18 values, with zeros, NaNs, infinities and subnormals, for `==`, `<` and the other comparisons, and
  `total_cmp`
- 100,000 random pairs for each of `+`, `-`, `*` and `/`

For the narrowings from `f64`, the oracle writes the nearest value, ties to even, which it finds by comparing distances
in `f64`, where they are exact.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>Fifteen planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- in the narrowings:
  - `f32` to `f16`: a value of 65536 or more is still rounded, instead of becoming infinity
  - `f32` to `f16`: the least subnormals become zero
  - `f64` to `f16`: a NaN keeps the wrong bits of its payload
  - `f32` to `bf16`: a NaN gets the wrong quiet bit
  - `f64` to `bf16`: a NaN keeps the wrong bits of its payload
- in the widenings:
  - `f16` to `f32`: a NaN gets the wrong quiet bit
  - `f16` to `f64`: a NaN's payload goes to the wrong place
  - `bf16` to `f32`: infinity is taken for a NaN
  - `bf16` to `f64`: a NaN's payload goes to the wrong place
- in the comparisons and tests:
  - the key of a negative `f16` is one too large, so `-0` and `+0` differ
  - `is_nan` of an infinity is `true`
  - `-` sets the wrong bit
  - `partial_cmp` of `bf16` gives `Less` where it should give `Greater`
  - `total_cmp` of `bf16` puts the negative NaNs in the wrong place
  - `copysign` drops the sign

Each was refused because a contract was no longer proved, or a proof no longer held at the values of the code. Thirteen
more were refused too, among them rounding ties to odd in `shift_round`, a wrong exponent in the widenings and a lost
leading one in the narrowings. They aren't counted: many proofs here restate the steps of the code, with its constants,
and those may have failed only because a step no longer looked the same. The sources without the bugs build again.

</details>

## Benchmarks

One conversion or operation of a value, and the lower the better. `Rust` is `half` 2.7.1, compiled by rustc 1.97 with
LTO. Rattle always assumes a processor with AVX2, and the last column lets rustc assume it too.

| Operation | This crate | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `f32` to `f16` | 4.39 ns | 1.86 ns | 1.55 ns |
| `f64` to `f16` | 1.90 ns | 1.86 ns | 1.55 ns |
| `f16` to `f32` | 2.66 ns | 1.86 ns | 1.55 ns |
| `f16` to `f64` | 2.82 ns | 1.86 ns | 1.86 ns |
| `f32` to `bf16` | 0.28 ns | 1.08 ns | 0.32 ns |
| `f64` to `bf16` | 2.35 ns | 2.17 ns | 2.17 ns |
| `bf16` to `f32` | 0.37 ns | 0.39 ns | 0.17 ns |
| `bf16` to `f64` | 2.80 ns | 1.62 ns | 1.62 ns |
| `f16` `<` | 0.35 ns | 1.09 ns | 0.14 ns |
| `f16` `+` | 4.41 ns | 4.99 ns | 4.99 ns |

This port is slower in most conversions of `f16`: 2.8 times as slow from `f32`, and 1.5 to 1.7 times as slow to `f32`
and `f64`. On this processor the Rust crate uses its instructions for these conversions, F16C, which have no branches;
this port works on the fields in whole numbers, with a branch for each kind of value, and the values of the benchmark
are of every kind, so the branches are often mispredicted. It is also slower from `bf16` to `f64` and, by 10 percent or
less, from `f64`. It is faster from `f32` to `bf16`, which is one rounding of the pattern, and in `+`.

Measured on an AMD EPYC 7B12 that other programs used too. Each number is the least of 75 measurements, 15 in each of 5
runs, over 4,096 values of all sizes.

`cargo run --release --manifest-path bench/rust/Cargo.toml` and `bazel run //bench` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `half` there.

### Why is `f16::from_f32(65520.0)` infinity?

65520 is just halfway between `MAX`, 65504, and 65536, the next power of two, which IEEE 754 treats as the next value
for this rule. Of the two, the even pattern is infinity's.

### Is arithmetic exact?

No arithmetic on 16 bits can be. Each operation is done in `f32` and rounded once to 16 bits. That this gives the same
as rounding the exact result is a theorem about these formats, but it isn't proved here; the tests compare it with the
Rust crate.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //half:half.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/half-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does. RustSec
lists no advisory for the Rust crate.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

half-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`half`](https://github.com/VoidStarKat/half-rs), which is under the MIT or Apache-2.0 license,
as you choose. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
