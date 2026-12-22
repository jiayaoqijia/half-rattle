// Copyright 2026 The half-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the conversions. This file also compiles against the Rust crate `half`, with which it compares: see
// README.md.

use half::{bf16, f16};
use std::hint::black_box;
use std::time::Instant;

// `best` is the time of all rounds together, each with `each` items.
fn report(name: &str, best: u64, rounds: usize, each: usize) {
    let hundredths = best * 100 / (rounds * each) as u64;
    println!("{:<34} {:>7}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

const RUNS: usize = 15;
const ROUNDS: usize = 200;
const COUNT: usize = 4096;

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *state >> 32
}

pub fn all() {
    let mut state = 20261222;
    let mut f32s: Vec<f32> = Vec::new();
    let mut f64s: Vec<f64> = Vec::new();
    let mut f16s: Vec<f16> = Vec::new();
    let mut bf16s: Vec<bf16> = Vec::new();
    for _ in 0..COUNT {
        // Values of all sizes that the narrow formats hold, with some outside them.
        let r = next(&mut state);
        let exponent = 100 + (r >> 24) % 60;
        f32s.push(f32::from_bits(((r & 0x807F_FFFF) as u32) | ((exponent as u32) << 23)));
        let s = next(&mut state) << 32 | next(&mut state);
        let exponent = 1000 + (s >> 52) % 60;
        f64s.push(f64::from_bits((s & 0x800F_FFFF_FFFF_FFFF) | (exponent << 52)));
        let h = next(&mut state);
        f16s.push(f16::from_bits(h as u16));
        bf16s.push(bf16::from_bits((h >> 16) as u16));
    }

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for &x in black_box(&f32s) {
                sum = sum.wrapping_add(f16::from_f32(x).to_bits() as u64);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("f32 to f16", best, ROUNDS, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for &x in black_box(&f64s) {
                sum = sum.wrapping_add(f16::from_f64(x).to_bits() as u64);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("f64 to f16", best, ROUNDS, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for &x in black_box(&f16s) {
                sum = sum.wrapping_add(x.to_f32().to_bits() as u64);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("f16 to f32", best, ROUNDS, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for &x in black_box(&f16s) {
                sum = sum.wrapping_add(x.to_f64().to_bits());
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("f16 to f64", best, ROUNDS, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for &x in black_box(&f32s) {
                sum = sum.wrapping_add(bf16::from_f32(x).to_bits() as u64);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("f32 to bf16", best, ROUNDS, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for &x in black_box(&f64s) {
                sum = sum.wrapping_add(bf16::from_f64(x).to_bits() as u64);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("f64 to bf16", best, ROUNDS, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for &x in black_box(&bf16s) {
                sum = sum.wrapping_add(x.to_f32().to_bits() as u64);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("bf16 to f32", best, ROUNDS, COUNT);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for &x in black_box(&bf16s) {
                sum = sum.wrapping_add(x.to_f64().to_bits());
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("bf16 to f64", best, ROUNDS, COUNT);

    let one = f16::ONE;
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for &x in black_box(&f16s) {
                sum = sum.wrapping_add((x < one) as u64);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("f16 compare, <", best, ROUNDS, COUNT);

    let one = f16::ONE;
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for &x in black_box(&f16s) {
                sum = sum.wrapping_add((x + one).to_bits() as u64);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("f16 add", best, ROUNDS, COUNT);
}
