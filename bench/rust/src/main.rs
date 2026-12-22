// Copyright 2026 The lexical-core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

pub fn parse64(s: &[u8]) -> f64 {
    lexical_core::parse::<f64>(s).unwrap_or(0.0)
}

pub fn parse_i64(s: &[u8]) -> i64 {
    lexical_core::parse::<i64>(s).unwrap_or(0)
}

pub fn parse_u32(s: &[u8]) -> u32 {
    lexical_core::parse::<u32>(s).unwrap_or(0)
}

pub fn write64(x: f64) -> usize {
    let mut buffer = [0u8; lexical_core::BUFFER_SIZE];
    lexical_core::write(x, &mut buffer).len()
}

pub fn write_u64(x: u64) -> usize {
    let mut buffer = [0u8; lexical_core::BUFFER_SIZE];
    lexical_core::write(x, &mut buffer).len()
}

fn main() {
    times::all();
}
