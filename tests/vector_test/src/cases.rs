// Copyright 2026 The lexical-core-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the library gives for them, as text. This file compiles against this library
// and against the Rust crate, through `crate::ints`, `crate::floats`, `crate::write_ints`, `crate::write64` and
// `crate::write32`, so what it writes says where they differ.

pub const GROUPS: usize = 12;

pub const NAMES: [&str; 12] = [
    "integer texts",
    "integer limits",
    "random integers",
    "float texts",
    "known hard floats",
    "random decimals",
    "decimals with a tail",
    "integers written",
    "f64 written, random bits",
    "f32 written, random bits",
    "f64 written, round numbers",
    "f32 written, round numbers",
];

const INT_TEXTS: [&str; 52] = [
    "", "+", "-", "0", "00", "+0", "-0", "-00", "+00", "1", "-1", "+1", "a", "+a", "-a", "1a", "1a2", "12 ", " 12",
    "+-1", "-+1", "--1", "++1", "0x10", "1_000", "1.5", "1e5", "\u{e9}", "1\u{e9}", "007", "-007", "255", "256",
    "-128", "-129", "127", "128", "65535", "65536", "-32768", "-32769", "4294967295", "4294967296", "-2147483648",
    "-2147483649", "18446744073709551615", "18446744073709551616", "9223372036854775807", "9223372036854775808",
    "-9223372036854775808", "-9223372036854775809", "000000000000000000000000000000255",
];

const FLOAT_TEXTS: [&str; 59] = [
    "", "+", "-", ".", "+.", "-.", "e", "e5", ".e5", "1e", "1e+", "1e-", "1E+x", "1.e5", "1.5e", "1..5", "1.5.5",
    "01", "1_000", " 1", "1 ", "0x10", "inf", "INF", "-Inf", "+inF", "infinity", "INFINITY", "-Infinity", "infinit",
    "infinityx", "infx", "in", "i", "nan", "NAN", "-nan", "+NaN", "nan(123)", "na", "nanx", "infinite", "1\u{e9}",
    "\u{e9}", "1e+05", "1e0005", "1e99999999999999999999", "1e-99999999999999999999", "0e99999999999999999999",
    "++1", "-+1", "+-1", "--1", "-.5", "+5.", "1e5e5", "1.5E-3.5", "iNfInItY", "nAn",
];

const MORE_FLOAT_TEXTS: [&str; 24] = [
    "-in", "-infx", "+e5", "E5", "-.x", "i5", "n.", "-nanx", ".inf", "+x", "x", ".x", "1.x", "1e5x", "-infinit",
    "+nan(", "00", "0.", ".0", "-.0e-0", "1e0", "1E-0005", "0e", "+i",
];

const HARD: [&str; 46] = [
    "2.2250738585072011e-308", "2.2250738585072012e-308", "2.2250738585072014E-308", "4.9406564584124654e-324",
    "2.4703282292062327e-324", "2.4703282292062328e-324", "1.7976931348623157e308", "1.7976931348623158e308",
    "1.7976931348623159e308", "179769313486231580793728971405301e276", "9007199254740993", "9007199254740992.5",
    "0.1", "0.3", "1e23", "8.98846567431158e307", "4.940656458412465441765687928682213723651e-324",
    "7.2057594037927933e16", "1e-400", "1e400", "123456789012345678901234567890",
    "0.000000000000000000000000000000000000000000001", "3.4028235e38", "3.4028236e38", "1.17549435e-38", "1.4e-45",
    "7.0e-46", "7.006492321624085e-46", "3.4028235677973366e38", "340282356779733661637539395458142568448",
    "1.00000005960464477539062499", "1.000000059604644775390625", "1.00000005960464477539062501", "1.448997445238699",
    "0e0", "-0", "-0.0e-999", "00000000000000000000000001", ".5", "5.", "+.5e+3", "4.4501477170144023e-308",
    "2.2250738585072011360574097967091319759348195463516456480234261097248222220210769455165295239081350879141491589130396211068700864386945946455276572074078206217433799881410632673292535522868813721490129811224514518898490572223072852551331557550159143974763979834118019993239625482890171070818506906306666559949382757725720157630626906633326475653000092458883164330377797918696120494973903778297049050510806099407302629371289589500035837999672072543043602840788957717961509455167482434710307026091446215722898802581825451803257070188608721131280795122334262883686223215037756666225039825343359745688844239002654981983854879482922068947216898310996983658468140228542433306603398508864458040010349339704275671864433837704860378616227717385456230658746790140867233276367187499e-308",
    "1e-45", "1.401298464324817e-45", "0.7006492321624085354618647916449580656401309709382578858785341419448955413429303e-45",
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

fn push_number(out: &mut Vec<u8>, v: u64) {
    let text = format!("{}", v);
    out.extend_from_slice(text.as_bytes());
}

fn random_decimal(st: &mut Stream, most: u64) -> Vec<u8> {
    let mut t = Vec::new();
    let sign = st.next() % 4;
    if sign == 0 {
        t.push(b'-');
    } else if sign == 1 {
        t.push(b'+');
    }
    let digits = 1 + st.next() % most;
    let point = st.next() % (digits + 2);
    let mut i = 0;
    while i < digits {
        if i == point {
            t.push(b'.');
        }
        t.push(b'0' + (st.next() % 10) as u8);
        i += 1;
    }
    if point == digits {
        t.push(b'.');
    }
    let mark = st.next() % 4;
    if mark != 0 {
        t.push(if mark == 1 { b'E' } else { b'e' });
        let s = st.next() % 3;
        if s == 0 {
            t.push(b'-');
        } else if s == 1 {
            t.push(b'+');
        }
        push_number(&mut t, st.next() % 400);
    }
    t
}

fn int_line(text: &[u8]) -> String {
    format!("{} {}", String::from_utf8_lossy(text), crate::ints(text))
}

fn float_line(text: &[u8]) -> String {
    format!("{} {}", String::from_utf8_lossy(text), crate::floats(text))
}

fn random_integer(st: &mut Stream) -> Vec<u8> {
    let mut t = Vec::new();
    let sign = st.next() % 4;
    if sign == 0 {
        t.push(b'-');
    } else if sign == 1 {
        t.push(b'+');
    }
    let zeros = st.next() % 8;
    if zeros < 2 {
        let mut i = 0;
        while i < zeros + 1 {
            t.push(b'0');
            i += 1;
        }
    }
    let digits = 1 + st.next() % 21;
    let mut i = 0;
    while i < digits {
        t.push(b'0' + (st.next() % 10) as u8);
        i += 1;
    }
    if st.next() % 8 == 0 {
        t.push(b"x. e-"[(st.next() % 5) as usize]);
        t.push(b'0' + (st.next() % 10) as u8);
    }
    t
}

// A value whose size is spread over all widths.
fn spread(st: &mut Stream) -> u64 {
    let bits = st.next() % 65;
    let v = st.next();
    if bits == 64 { v } else { v % (1u64 << bits) }
}

pub fn group(number: usize) -> Vec<String> {
    let mut lines = Vec::new();
    if number == 0 {
        for t in INT_TEXTS.iter() {
            lines.push(int_line(t.as_bytes()));
        }
    } else if number == 1 {
        let limits: [u64; 8] = [
            255, 32767, 65535, 2147483647, 4294967295, 9223372036854775807, 18446744073709551615, 127,
        ];
        for &l in limits.iter() {
            let mut k = 0;
            while k < 3 {
                let v = l.wrapping_sub(1).wrapping_add(k);
                for prefix in ["", "+", "-", "000", "-000", "+000"].iter() {
                    let t = format!("{}{}", prefix, v);
                    lines.push(int_line(t.as_bytes()));
                }
                if k < 2 {
                    let t = format!("{}{}", v, 0);
                    lines.push(int_line(t.as_bytes()));
                }
                k += 1;
            }
            let t = format!("{}1", l);
            lines.push(int_line(t.as_bytes()));
        }
    } else if number == 2 {
        let mut st = Stream::new(0x9e3779b97f4a7c15);
        let mut i = 0;
        while i < 20000 {
            let t = random_integer(&mut st);
            lines.push(int_line(&t));
            i += 1;
        }
    } else if number == 3 {
        for t in FLOAT_TEXTS.iter() {
            lines.push(float_line(t.as_bytes()));
        }
        for t in MORE_FLOAT_TEXTS.iter() {
            lines.push(float_line(t.as_bytes()));
        }
    } else if number == 4 {
        for t in HARD.iter() {
            lines.push(float_line(t.as_bytes()));
        }
    } else if number == 5 {
        let mut st = Stream::new(0x2545f4914f6cdd1d);
        let mut i = 0;
        while i < 20000 {
            let most = if i % 2 == 0 { 8 } else { 25 };
            let t = random_decimal(&mut st, most);
            lines.push(float_line(&t));
            i += 1;
        }
    } else if number == 6 {
        let mut st = Stream::new(0x5851f42d4c957f2d);
        let tails: [&[u8]; 8] = [b" kg", b"x", b"e", b"E+", b".", b"..5", b"e5e5", b"-"];
        let mut i = 0;
        while i < 8000 {
            let mut t = random_decimal(&mut st, 12);
            t.extend_from_slice(tails[(st.next() % 8) as usize]);
            lines.push(float_line(&t));
            i += 1;
        }
    } else if number == 7 {
        let edges: [u64; 12] = [
            0, 1, 9, 10, 99, 100, 127, 128, 255, 256, 18446744073709551615, 9223372036854775808,
        ];
        for &v in edges.iter() {
            lines.push(crate::write_ints(v));
        }
        let mut st = Stream::new(0x853c49e6748fea9b);
        let mut i = 0;
        while i < 10000 {
            lines.push(crate::write_ints(spread(&mut st)));
            i += 1;
        }
    } else if number == 8 {
        let mut st = Stream::new(0xda942042e4dd58b5);
        let mut i = 0;
        while i < 20000 {
            lines.push(crate::write64(st.next()));
            i += 1;
        }
    } else if number == 9 {
        let mut st = Stream::new(0x94d049bb133111eb);
        let mut i = 0;
        while i < 20000 {
            lines.push(crate::write32((st.next() >> 32) as u32));
            i += 1;
        }
    } else if number == 10 {
        let specials: [u64; 10] = [
            0, 0x8000000000000000, 0x7ff0000000000000, 0xfff0000000000000, 0x7ff8000000000000, 0xfff8000000000001, 1,
            0x000fffffffffffff, 0x0010000000000000, 0x7fefffffffffffff,
        ];
        for &b in specials.iter() {
            lines.push(crate::write64(b));
        }
        let mut e = -330;
        while e <= 310 {
            let t = format!("1e{}", e);
            for m in ["1", "1.5", "9.999", "123456789", "2.5"].iter() {
                let t = format!("{}e{}", m, e);
                lines.push(crate::write64(crate::bits64(t.as_bytes())));
            }
            lines.push(crate::write64(crate::bits64(t.as_bytes())));
            e += 1;
        }
    } else if number == 11 {
        let specials: [u32; 8] = [0, 0x80000000, 0x7f800000, 0xff800000, 0x7fc00000, 1, 0x007fffff, 0x7f7fffff];
        for &b in specials.iter() {
            lines.push(crate::write32(b));
        }
        let mut e = -50;
        while e <= 40 {
            for m in ["1", "1.5", "9.999", "16777216", "2.5"].iter() {
                let t = format!("{}e{}", m, e);
                lines.push(crate::write32(crate::bits32(t.as_bytes())));
            }
            e += 1;
        }
    }
    lines
}
