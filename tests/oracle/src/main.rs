// Copyright 2026 The half-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `half` 2.7.1 gives for each case of `tests/vector_test/src/cases.rs`, one line for each
//! case. For the narrowings from f64 it writes instead the nearest value, ties to even, which it finds by comparing
//! distances in f64, where they are exact; it says on standard error how often the crate gives another.

use half::{bf16, f16};
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};

#[path = "../../vector_test/src/cases.rs"]
mod cases;

static SEEN: AtomicU64 = AtomicU64::new(0);
static OTHER: AtomicU64 = AtomicU64::new(0);

// The value of a pattern without its sign; the pattern of infinity stands for the next value after the largest.
fn value(p: u16, brain: bool) -> f64 {
    if brain {
        if p == 0x7F80 {
            2.0f64.powi(128)
        } else {
            bf16::from_bits(p).to_f64()
        }
    } else if p == 0x7C00 {
        65536.0
    } else {
        f16::from_bits(p).to_f64()
    }
}

fn exact(x: u64, brain: bool) -> u16 {
    let v = f64::from_bits(x);
    let crate_bits = if brain { bf16::from_f64(v).to_bits() } else { f16::from_f64(v).to_bits() };
    if v.is_nan() {
        return crate_bits;
    }
    let infinity: u16 = if brain { 0x7F80 } else { 0x7C00 };
    let sign = ((x >> 63) as u16) << 15;
    let a = v.abs();
    let mut best = (crate_bits & 0x7FFF).min(infinity);
    if a.is_infinite() {
        best = infinity;
    } else {
        loop {
            let mut next = best;
            let mut lo = if best == 0 { 0 } else { best - 1 };
            let hi = if best == infinity { infinity } else { best + 1 };
            while lo <= hi {
                let d = (a - value(lo, brain)).abs();
                let e = (a - value(next, brain)).abs();
                if d < e || (d == e && lo % 2 == 0 && next % 2 == 1) {
                    next = lo;
                }
                lo += 1;
            }
            if next == best {
                break;
            }
            best = next;
        }
    }
    let answer = sign | best;
    SEEN.fetch_add(1, Ordering::Relaxed);
    if answer != crate_bits {
        OTHER.fetch_add(1, Ordering::Relaxed);
    }
    answer
}

pub fn f16_of_f64(x: u64) -> u16 {
    exact(x, false)
}

pub fn bf16_of_f64(x: u64) -> u16 {
    exact(x, true)
}

fn main() {
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for number in 0..cases::GROUPS {
        for line in cases::group(number) {
            writeln!(out, "{line}").unwrap();
        }
    }
    out.flush().unwrap();
    eprintln!(
        "narrowings from f64: the Rust crate gives another pattern than the nearest in {} of {} cases",
        OTHER.load(Ordering::Relaxed),
        SEEN.load(Ordering::Relaxed)
    );
}
