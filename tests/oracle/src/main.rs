// Copyright 2026 The lexical-core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `lexical-core` 1.0.6 gives for each case of `tests/vector_test/src/cases.rs`, one line
//! for each case.

use std::io::Write;

#[path = "../../vector_test/src/cases.rs"]
mod cases;

fn err(e: lexical_core::Error) -> String {
    format!("{:?}", e)
}

macro_rules! both {
    ($t:ty, $text:expr) => {{
        let whole = match lexical_core::parse::<$t>($text) {
            Ok(v) => format!("{}", v),
            Err(e) => err(e),
        };
        let partial = match lexical_core::parse_partial::<$t>($text) {
            Ok((v, n)) => format!("{}/{}", v, n),
            Err(e) => err(e),
        };
        format!("{} {}", whole, partial)
    }};
}

macro_rules! floats {
    ($t:ty, $text:expr) => {{
        let whole = match lexical_core::parse::<$t>($text) {
            Ok(v) => format!("{:x}", v.to_bits()),
            Err(e) => err(e),
        };
        let partial = match lexical_core::parse_partial::<$t>($text) {
            Ok((v, n)) => format!("{:x}/{}", v.to_bits(), n),
            Err(e) => err(e),
        };
        format!("{} {}", whole, partial)
    }};
}

macro_rules! written {
    ($v:expr, $buffer:expr) => {
        String::from_utf8_lossy(lexical_core::write($v, $buffer)).to_string()
    };
}

pub fn ints(text: &[u8]) -> String {
    format!(
        "{} {} {} {} {} {} {} {} {} {}",
        both!(u8, text),
        both!(u16, text),
        both!(u32, text),
        both!(u64, text),
        both!(usize, text),
        both!(i8, text),
        both!(i16, text),
        both!(i32, text),
        both!(i64, text),
        both!(isize, text)
    )
}

pub fn floats(text: &[u8]) -> String {
    format!("{} {}", floats!(f64, text), floats!(f32, text))
}

pub fn write_ints(v: u64) -> String {
    let mut b = [0u8; lexical_core::BUFFER_SIZE];
    format!(
        "{} {} {} {} {} {} {} {} {} {}",
        written!(v as u8, &mut b),
        written!(v as u16, &mut b),
        written!(v as u32, &mut b),
        written!(v, &mut b),
        written!(v as usize, &mut b),
        written!(v as i8, &mut b),
        written!(v as i16, &mut b),
        written!(v as i32, &mut b),
        written!(v as i64, &mut b),
        written!(v as isize, &mut b)
    )
}

pub fn write64(bits: u64) -> String {
    let mut b = [0u8; lexical_core::BUFFER_SIZE];
    format!("{:016x} {}", bits, written!(f64::from_bits(bits), &mut b))
}

pub fn write32(bits: u32) -> String {
    let mut b = [0u8; lexical_core::BUFFER_SIZE];
    format!("{:08x} {}", bits, written!(f32::from_bits(bits), &mut b))
}

pub fn bits64(text: &[u8]) -> u64 {
    match lexical_core::parse::<f64>(text) {
        Ok(x) => x.to_bits(),
        Err(_) => 0,
    }
}

pub fn bits32(text: &[u8]) -> u32 {
    match lexical_core::parse::<f32>(text) {
        Ok(x) => x.to_bits(),
        Err(_) => 0,
    }
}

fn main() {
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    for number in 0..cases::GROUPS {
        for line in cases::group(number) {
            writeln!(out, "{}", line).unwrap();
        }
    }
}
