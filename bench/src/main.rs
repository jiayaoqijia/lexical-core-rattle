// Copyright 2026 The lexical-core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

pub fn parse64(s: &[u8]) -> f64 {
    match lexical_core::parse::<f64>(s) {
        Ok(x) => x,
        Err(_) => 0.0,
    }
}

pub fn parse_i64(s: &[u8]) -> i64 {
    match lexical_core::parse::<i64>(s) {
        Ok(x) => x,
        Err(_) => 0,
    }
}

pub fn parse_u32(s: &[u8]) -> u32 {
    match lexical_core::parse::<u32>(s) {
        Ok(x) => x,
        Err(_) => 0,
    }
}

pub fn write64(x: f64) -> usize {
    let mut buffer = lexical_core::Buffer::new();
    lexical_core::write(x, &mut buffer).len()
}

pub fn write_u64(x: u64) -> usize {
    let mut buffer = lexical_core::Buffer::new();
    lexical_core::write(x, &mut buffer).len()
}

fn main() {
    times::all();
}
