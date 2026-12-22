// Copyright 2026 The lexical-core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Goes over the cases and compares each line with that of the file named on the command line, which tests/oracle
// wrote.

mod cases;

use lexical_core::{Buffer, Error};

fn err(e: Error) -> String {
    match e {
        Error::Overflow(i) => format!("Overflow({})", i),
        Error::Underflow(i) => format!("Underflow({})", i),
        Error::InvalidDigit(i) => format!("InvalidDigit({})", i),
        Error::Empty(i) => format!("Empty({})", i),
        Error::EmptyMantissa(i) => format!("EmptyMantissa({})", i),
        Error::EmptyExponent(i) => format!("EmptyExponent({})", i),
    }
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
    let mut b = Buffer::new();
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
    let mut b = Buffer::new();
    format!("{:016x} {}", bits, written!(f64::from_bits(bits), &mut b))
}

pub fn write32(bits: u32) -> String {
    let mut b = Buffer::new();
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

// A line of a written float, such as `3fb999999999999a 0.1`, whose text reads back as the float of its bits; the
// standard library and lexical-core can write different digits for the same float.
fn reads_back(line: &[u8], wide: bool) -> bool {
    let mut space = 0;
    while space < line.len() && line[space] != b' ' {
        space += 1;
    }
    if space >= line.len() {
        return false;
    }
    let shown = String::from_utf8_lossy(&line[..space]).to_string();
    let text = &line[space + 1..];
    if wide {
        match lexical_core::parse::<f64>(text) {
            Ok(x) => format!("{:016x}", x.to_bits()) == shown,
            Err(_) => false,
        }
    } else {
        match lexical_core::parse::<f32>(text) {
            Ok(x) => format!("{:08x}", x.to_bits()) == shown,
            Err(_) => false,
        }
    }
}

// The end of the line that starts at `from`.
fn line_end(data: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != b'\n' {
        i += 1;
    }
    i
}
fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    let mut other_digits = 0;
    let mut from = 0;
    for number in 0..cases::GROUPS {
        let lines = cases::group(number);
        let mut wrong = 0;
        for line in &lines {
            let end = line_end(&data, from);
            let written = number >= 8;
            let wide = number == 8 || number == 10;
            if from < data.len() && line.as_bytes() == &data[from..end] {
                passed += 1;
            } else if written && from < data.len() && line.len() > 9 && end - from > 9
                && line.as_bytes()[..8] == data[from..from + 8]
                && reads_back(line.as_bytes(), wide) && reads_back(&data[from..end], wide)
            {
                other_digits += 1;
                if other_digits <= 30 {
                    println!("same float, other digits: {}", line);
                    println!("              lexical-core: {}", String::from_utf8_lossy(&data[from..end]));
                }
            } else {
                failed += 1;
                wrong += 1;
                if wrong <= 3 {
                    println!("wrong: {}", line);
                    if from < data.len() {
                        println!("   not: {}", String::from_utf8_lossy(&data[from..end]));
                    }
                }
            }
            from = end + 1;
        }
        println!("{:<28} {:>8} cases, {} wrong", cases::NAMES[number], lines.len(), wrong);
    }
    if from < data.len() {
        println!("the file has more lines than there are cases");
        failed += 1;
    }
    println!("vector_test: {} passed, {} failed, {} written floats with other digits for the same float", passed, failed,
        other_digits);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
