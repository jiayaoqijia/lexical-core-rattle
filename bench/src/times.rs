// Copyright 2026 The lexical-core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times parsing and writing. This file also compiles against the Rust crate `lexical-core`, through `crate::parse64`,
// `crate::parse_i64`, `crate::parse_u32`, `crate::write64` and `crate::write_u64`, with which it compares: see
// README.md.

use std::hint::black_box;
use std::time::Instant;

// `best` is the time of all rounds together, each with `each` items.
fn report(name: &str, best: u64, rounds: usize, each: usize) {
    let hundredths = best * 100 / (rounds * each) as u64;
    println!("{:<34} {:>7}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

const RUNS: usize = 15;
const ROUNDS: usize = 50;
const COUNT: usize = 4096;

fn next(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *state >> 32
}

fn wide(state: &mut u64) -> u64 {
    let high = next(state);
    let low = next(state);
    (high << 32) | low
}

// Digits, a point among them, and perhaps an exponent.
fn text(state: &mut u64, digits: u64, exponent: bool) -> Vec<u8> {
    let mut t = Vec::new();
    let point = 1 + next(state) % digits;
    let mut i = 0;
    while i < digits {
        if i == point {
            t.push(b'.');
        }
        t.push(b'0' + (next(state) % 10) as u8);
        i += 1;
    }
    if exponent {
        t.push(b'e');
        if next(state) % 2 == 0 {
            t.push(b'-');
        }
        let e = next(state) % 300;
        let s = format!("{}", e);
        t.extend_from_slice(s.as_bytes());
    }
    t
}

fn time_texts(name: &str, texts: &Vec<Vec<u8>>, kind: usize) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: u64 = 0;
            for t in black_box(texts) {
                let v = if kind == 0 {
                    crate::parse64(t).to_bits()
                } else if kind == 1 {
                    crate::parse_i64(t) as u64
                } else {
                    crate::parse_u32(t) as u64
                };
                sum = sum.wrapping_add(v);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, ROUNDS, texts.len());
}

fn time_values(name: &str, values: &Vec<u64>, kind: usize) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..ROUNDS {
            let mut sum: usize = 0;
            for &v in black_box(values) {
                let n = if kind == 0 { crate::write64(f64::from_bits(v)) } else { crate::write_u64(v) };
                sum = sum.wrapping_add(n);
            }
            black_box(sum);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, ROUNDS, values.len());
}

pub fn all() {
    let mut state = 20261223;
    let mut short: Vec<Vec<u8>> = Vec::new();
    let mut scientific: Vec<Vec<u8>> = Vec::new();
    let mut ints: Vec<Vec<u8>> = Vec::new();
    let mut small: Vec<Vec<u8>> = Vec::new();
    let mut floats: Vec<u64> = Vec::new();
    let mut words: Vec<u64> = Vec::new();
    for _ in 0..COUNT {
        let digits = 1 + next(&mut state) % 8;
        short.push(text(&mut state, digits, false));
        scientific.push(text(&mut state, 16, true));
        let v = wide(&mut state) as i64 >> (next(&mut state) % 64);
        ints.push(format!("{}", v).into_bytes());
        small.push(format!("{}", next(&mut state) % 100000).into_bytes());
        let x = (next(&mut state) as f64) / ((1 + next(&mut state) % 1000) as f64);
        floats.push(x.to_bits());
        words.push(wide(&mut state) >> (next(&mut state) % 64));
    }
    time_texts("parse f64, up to 8 digits", &short, 0);
    time_texts("parse f64, with exponent", &scientific, 0);
    time_texts("parse i64", &ints, 1);
    time_texts("parse u32, up to 5 digits", &small, 2);
    time_values("write f64", &floats, 0);
    time_values("write u64", &words, 1);
}
