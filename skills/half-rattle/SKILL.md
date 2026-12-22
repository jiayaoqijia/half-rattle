---
name: half-rattle
description: "Use half-rattle, proved 16-bit floats for Rattle. Use when Rattle code (.rt files) stores or reads f16 or bf16 values, as in machine learning weights, graphics, sensors or file formats; rounds an f32 or f64 to 16 bits; compares such values; when porting Rust code that uses the `half` crate; or when a proof has to say which 16-bit pattern a float becomes."
license: GPL-3.0-only
---

# half-rattle

The types `f16` (IEEE 754 binary16) and `bf16` (bfloat16), with the interface of the Rust crate `half`. The
conversions are proved, so your own proofs can build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `half-rattle`. If there is none, clone `https://github.com/jiayaoqijia/half-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "half_rattle")
   local_path_override(module_name = "half_rattle", path = "../half-rattle")
   ```

3. Add `"@half_rattle//half"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use half::{bf16, f16};

let h = f16::from_f32(0.1);                   // the nearest f16, ties to even
let back: f32 = h.to_f32();                   // exact: 0.099975586
let d = f16::from_f64(x);                     // rounded once, straight from the f64
let b = bf16::from_f32(1.0 / 3.0);            // 0.33398438
let bits: u16 = h.to_bits();                  // and f16::from_bits(bits)
let wide = f32::from(h);                      // also f64::from(h)
let sum = h + f16::ONE;                       // done in f32, then rounded
if h < f16::MAX && !h.is_nan() { }
```

- **Too large a value becomes infinity**: 65520.0 and above for `f16`. Values below half the least subnormal become
  zero, with their sign.
- **NaNs stay NaNs** with their sign. Narrowing keeps the first payload bits and sets the quiet bit; widening keeps the
  payload and sets the quiet bit too.
- **`==` and `<` are those of IEEE 754**: `NaN != NaN`, and `-0 == +0`. `total_cmp` orders every pattern.
- **Arithmetic is tested, not proved.** Its contract says only that it ends without a precondition.
- **Missing**: `Display`, `FromStr`, `num-traits`, `serde`, slice conversions, `max`, `min`, `clamp`, `signum`,
  `classify`, the byte conversions and the mathematical constants.

## Prove with it

`Rattle.half.specs` has the definitions. A pattern is an `ℕ`; a contract sees an `f16` or `bf16` value `v` as its
pattern `v.bits`. An f32 or f64 is seen through `of_f32` and `of_f64`, its pattern.

| Word | Meaning |
|:--|:--|
| `F16OfF32 x h`, `F16OfF64 x h`, `BF16OfF32 x h`, `BF16OfF64 x h` | `h` is the pattern that `x` narrows to |
| `F32OfF16 h y`, `F64OfF16 h y`, `F32OfBF16 h y`, `F64OfBF16 h y` | `y` is the pattern that `h` widens to |
| `magnitude w m` | The value of a pattern without its sign, in units of the format's least value; `w` is 10 or 7 |
| `Nearest w top num den h` | `h` is nearest to `num / den` units, ties to even, with `top` the pattern of infinity |
| `is_number inf h`, `key h`, `less inf a b`, `equal inf a b`, `compare inf a b` | The IEEE comparisons, with `inf` 31744 for `f16` and 32640 for `bf16` |
| `total_key h` | The place of a pattern in `total_cmp`'s order |

After a call, the facts are:

| Call | The fact |
|:--|:--|
| `f16::from_f32(x)` | `F16OfF32 (of_f32 x) result.bits`, and so on for the other three |
| `h.to_f32()` | `F32OfF16 h.bits (of_f32 result)`, and so on |
| `a == b` | `result ≡ equal 31744 a.bits b.bits` |
| `a.partial_cmp(&b)` | `result ≡ compare 31744 a.bits b.bits` |
| `h.is_nan()` | `result ≡ ltb 31744 (h.bits % 32768)` |

`PartialEq` and `PartialOrd` come with their laws, so sorting and searching proofs of the standard library apply.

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
