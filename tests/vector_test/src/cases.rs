// Copyright 2026 The half-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the library gives for them, as text. This file compiles against this library
// and against the Rust crate, so what it writes says where they differ. The narrowings from f64 call
// `crate::f16_of_f64` and `crate::bf16_of_f64`: here this library, and in the oracle an exact reference, since the
// Rust crate rounds twice on some machines.

use half::{bf16, f16};
use std::cmp::Ordering;

pub const GROUPS: usize = 16;

pub const NAMES: [&str; 16] = [
    "f16 to f32, all",
    "f16 to f64, all",
    "bf16 to f32, all",
    "bf16 to f64, all",
    "f32 to f16, all, digests",
    "f32 to bf16, all, digests",
    "f64 to f16, near halves",
    "f64 to bf16, near halves",
    "f64 to f16, random",
    "f64 to bf16, random",
    "f16 tests, all",
    "bf16 tests, all",
    "f16 comparisons",
    "bf16 comparisons",
    "f16 arithmetic",
    "bf16 arithmetic",
];

const F16_SAMPLES: [u16; 18] = [
    0x0000, 0x8000, 0x0001, 0x8001, 0x3C00, 0xBC00, 0x7BFF, 0xFBFF, 0x7C00, 0xFC00, 0x7E00, 0xFE00, 0x7C01, 0x0400,
    0x03FF, 0x3555, 0x4248, 0xC248,
];

const BF16_SAMPLES: [u16; 18] = [
    0x0000, 0x8000, 0x0001, 0x8001, 0x3F80, 0xBF80, 0x7F7F, 0xFF7F, 0x7F80, 0xFF80, 0x7FC0, 0xFFC0, 0x7F81, 0x0080,
    0x007F, 0x3EAB, 0x4049, 0xC049,
];

// A fixed stream of numbers, so that both programs see the same cases.
struct Stream {
    state: u64,
}

impl Stream {
    fn new(seed: u64) -> Stream {
        Stream { state: seed }
    }

    fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
}

fn digest(h: u64, v: u16) -> u64 {
    (h ^ (v as u64)).wrapping_mul(0x0000_0100_0000_01B3)
}

fn ordering(o: Option<Ordering>) -> &'static str {
    match o {
        Some(Ordering::Less) => "less",
        Some(Ordering::Equal) => "equal",
        Some(Ordering::Greater) => "greater",
        None => "none",
    }
}

fn total(o: Ordering) -> &'static str {
    match o {
        Ordering::Less => "less",
        Ordering::Equal => "equal",
        Ordering::Greater => "greater",
    }
}

fn yes(b: bool) -> &'static str {
    if b {
        "1"
    } else {
        "0"
    }
}

// A result of arithmetic: the pattern, or only `nan`, since which NaN an operation gives is not fixed.
fn shown16(x: f16) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        format!("{:04x}", x.to_bits())
    }
}

fn shownb16(x: bf16) -> String {
    if x.is_nan() {
        "nan".to_string()
    } else {
        format!("{:04x}", x.to_bits())
    }
}

// Patterns of f64 at, just below and just above the halfway point between two neighbouring values of the narrow
// format, of both signs. `step` is the pattern of the narrow format's first value past its largest.
fn near_halves(lines: &mut Vec<String>, brain: bool) {
    let last: u16 = if brain { 0x7F7F } else { 0x7BFF };
    let mut p: u16 = 0;
    while p <= last {
        let low = if brain { bf16::from_bits(p).to_f64() } else { f16::from_bits(p).to_f64() };
        let high = if p == last {
            if brain {
                2.0f64 * bf16::from_bits(last).to_f64() - bf16::from_bits(last - 1).to_f64()
            } else {
                65536.0f64
            }
        } else if brain {
            bf16::from_bits(p + 1).to_f64()
        } else {
            f16::from_bits(p + 1).to_f64()
        };
        let middle = (low + high) / 2.0;
        let bits = middle.to_bits();
        let mut k = 0;
        while k < 6 {
            let x = match k {
                0 => bits,
                1 => bits - 1,
                2 => bits + 1,
                3 => bits | 0x8000_0000_0000_0000,
                4 => (bits - 1) | 0x8000_0000_0000_0000,
                _ => (bits + 1) | 0x8000_0000_0000_0000,
            };
            let r = if brain { crate::bf16_of_f64(x) } else { crate::f16_of_f64(x) };
            lines.push(format!("{:016x} {:04x}", x, r));
            k += 1;
        }
        p += 1;
    }
}

fn random64(lines: &mut Vec<String>, brain: bool) {
    let mut s = Stream::new(if brain { 0x9E37_79B9_7F4A_7C15 } else { 0x2545_F491_4F6C_DD1D });
    let mut i = 0;
    while i < 200_000 {
        let raw = s.next();
        // Most random patterns are far outside the range of 16 bits, so most cases put the exponent near it.
        let x = if i % 4 == 0 {
            raw
        } else {
            let exponent = if brain { 0x37F + (raw >> 52) % 0x101 } else { 0x3E0 + (raw >> 52) % 0x40 };
            (raw & 0x800F_FFFF_FFFF_FFFF) | (exponent << 52)
        };
        let r = if brain { crate::bf16_of_f64(x) } else { crate::f16_of_f64(x) };
        lines.push(format!("{:016x} {:04x}", x, r));
        i += 1;
    }
}

pub fn group(number: usize) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    match number {
        0 => {
            for h in 0..65536u32 {
                lines.push(format!("{:04x} {:08x}", h, f16::from_bits(h as u16).to_f32().to_bits()));
            }
        }
        1 => {
            for h in 0..65536u32 {
                lines.push(format!("{:04x} {:016x}", h, f16::from_bits(h as u16).to_f64().to_bits()));
            }
        }
        2 => {
            for h in 0..65536u32 {
                lines.push(format!("{:04x} {:08x}", h, bf16::from_bits(h as u16).to_f32().to_bits()));
            }
        }
        3 => {
            for h in 0..65536u32 {
                lines.push(format!("{:04x} {:016x}", h, bf16::from_bits(h as u16).to_f64().to_bits()));
            }
        }
        4 | 5 => {
            for high in 0..65536u32 {
                let mut d: u64 = 0xCBF2_9CE4_8422_2325;
                for low in 0..65536u32 {
                    let x = f32::from_bits((high << 16) | low);
                    let r = if number == 4 { f16::from_f32(x).to_bits() } else { bf16::from_f32(x).to_bits() };
                    d = digest(d, r);
                }
                lines.push(format!("{:04x} {:016x}", high, d));
            }
        }
        6 => near_halves(&mut lines, false),
        7 => near_halves(&mut lines, true),
        8 => random64(&mut lines, false),
        9 => random64(&mut lines, true),
        10 => {
            for h in 0..65536u32 {
                let x = f16::from_bits(h as u16);
                lines.push(format!(
                    "{:04x} {}{}{}{}{}{} {:04x} {:04x} {:04x}",
                    h,
                    yes(x.is_nan()),
                    yes(x.is_infinite()),
                    yes(x.is_finite()),
                    yes(x.is_normal()),
                    yes(x.is_sign_positive()),
                    yes(x.is_sign_negative()),
                    (-x).to_bits(),
                    x.copysign(f16::NEG_ONE).to_bits(),
                    x.copysign(f16::ONE).to_bits()
                ));
            }
        }
        11 => {
            for h in 0..65536u32 {
                let x = bf16::from_bits(h as u16);
                lines.push(format!(
                    "{:04x} {}{}{}{}{}{} {:04x} {:04x} {:04x}",
                    h,
                    yes(x.is_nan()),
                    yes(x.is_infinite()),
                    yes(x.is_finite()),
                    yes(x.is_normal()),
                    yes(x.is_sign_positive()),
                    yes(x.is_sign_negative()),
                    (-x).to_bits(),
                    x.copysign(bf16::NEG_ONE).to_bits(),
                    x.copysign(bf16::ONE).to_bits()
                ));
            }
        }
        12 => {
            lines.push(format!(
                "constants {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x}",
                f16::ZERO.to_bits(),
                f16::NEG_ZERO.to_bits(),
                f16::ONE.to_bits(),
                f16::NEG_ONE.to_bits(),
                f16::INFINITY.to_bits(),
                f16::NEG_INFINITY.to_bits(),
                f16::NAN.to_bits(),
                f16::MAX.to_bits(),
                f16::MIN.to_bits(),
                f16::MIN_POSITIVE.to_bits(),
                f16::MIN_POSITIVE_SUBNORMAL.to_bits(),
                f16::EPSILON.to_bits(),
                f16::from_f32(1.0).to_bits()
            ));
            for a in F16_SAMPLES {
                for b in F16_SAMPLES {
                    let (x, y) = (f16::from_bits(a), f16::from_bits(b));
                    lines.push(format!(
                        "{:04x} {:04x} {} {}{}{}{}{}{} {}",
                        a,
                        b,
                        ordering(x.partial_cmp(&y)),
                        yes(x == y),
                        yes(x != y),
                        yes(x < y),
                        yes(x <= y),
                        yes(x > y),
                        yes(x >= y),
                        total(x.total_cmp(&y))
                    ));
                }
            }
        }
        13 => {
            lines.push(format!(
                "constants {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x} {:04x}",
                bf16::ZERO.to_bits(),
                bf16::NEG_ZERO.to_bits(),
                bf16::ONE.to_bits(),
                bf16::NEG_ONE.to_bits(),
                bf16::INFINITY.to_bits(),
                bf16::NEG_INFINITY.to_bits(),
                bf16::NAN.to_bits(),
                bf16::MAX.to_bits(),
                bf16::MIN.to_bits(),
                bf16::MIN_POSITIVE.to_bits(),
                bf16::MIN_POSITIVE_SUBNORMAL.to_bits(),
                bf16::EPSILON.to_bits(),
                bf16::from_f32(1.0).to_bits()
            ));
            for a in BF16_SAMPLES {
                for b in BF16_SAMPLES {
                    let (x, y) = (bf16::from_bits(a), bf16::from_bits(b));
                    lines.push(format!(
                        "{:04x} {:04x} {} {}{}{}{}{}{} {}",
                        a,
                        b,
                        ordering(x.partial_cmp(&y)),
                        yes(x == y),
                        yes(x != y),
                        yes(x < y),
                        yes(x <= y),
                        yes(x > y),
                        yes(x >= y),
                        total(x.total_cmp(&y))
                    ));
                }
            }
        }
        14 => {
            let mut s = Stream::new(0x0123_4567_89AB_CDEF);
            for _ in 0..100_000 {
                let r = s.next();
                let (a, b) = ((r & 0xFFFF) as u16, ((r >> 16) & 0xFFFF) as u16);
                let (x, y) = (f16::from_bits(a), f16::from_bits(b));
                lines.push(format!(
                    "{:04x} {:04x} {} {} {} {}",
                    a,
                    b,
                    shown16(x + y),
                    shown16(x - y),
                    shown16(x * y),
                    shown16(x / y)
                ));
            }
        }
        _ => {
            let mut s = Stream::new(0x0FED_CBA9_8765_4321);
            for _ in 0..100_000 {
                let r = s.next();
                let (a, b) = ((r & 0xFFFF) as u16, ((r >> 16) & 0xFFFF) as u16);
                let (x, y) = (bf16::from_bits(a), bf16::from_bits(b));
                lines.push(format!(
                    "{:04x} {:04x} {} {} {} {}",
                    a,
                    b,
                    shownb16(x + y),
                    shownb16(x - y),
                    shownb16(x * y),
                    shownb16(x / y)
                ));
            }
        }
    }
    lines
}
