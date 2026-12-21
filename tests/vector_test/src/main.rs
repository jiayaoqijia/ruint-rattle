// Copyright 2026 The ruint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use ruint::U256;
use std::cmp::Ordering;

fn number(word: &Vec<u8>) -> U256 {
    match U256::try_from_be_slice(word) {
        Some(n) => n,
        None => U256::MAX,
    }
}

fn size(word: &Vec<u8>) -> usize {
    number(word).wrapping_to_u64() as usize
}

fn put_number(out: &mut Vec<u8>, a: U256) {
    put(out, &a.to_be_bytes());
}

fn put_option(out: &mut Vec<u8>, a: Option<U256>) {
    match a {
        Some(a) => {
            put_flag(out, true);
            put_number(out, a);
        }
        None => {
            put_flag(out, false);
            put_number(out, U256::ZERO);
        }
    }
}

fn put_size(out: &mut Vec<u8>, it: u64) {
    put(out, &it.to_be_bytes());
}

fn put_all(out: &mut Vec<u8>, all: (U256, bool), checked: Option<U256>) {
    put_number(out, all.0);
    put_flag(out, all.1);
    put_option(out, checked);
}

// The text that a word of the file spells
fn text(word: &Vec<u8>) -> String {
    let mut text = String::new();
    for &c in word.as_slice() {
        text.push(c as char);
    }
    text
}

// What this library gives for a case.
fn answer(kind: u8, words: &Vec<Vec<u8>>) -> Vec<u8> {
    let mut list = Vec::new();
    let out = &mut list;
    let last = &words[words.len() - 1];
    if kind == b'f' {
        let base = last[0] as u64;
        if base >= 2 && base <= 36 {
            put_option(out, U256::from_str_radix(&text(&words[0]), base));
        }
        return list;
    }
    if kind == b'y' {
        put_option(out, U256::try_from_be_slice(last));
        return list;
    }
    let a = number(&words[0]);
    if words.len() == 1 {
        if kind == b'n' {
            put_all(out, a.overflowing_neg(), a.checked_neg());
            put_number(out, !a);
        } else if kind == b'l' {
            put_size(out, a.bit_len() as u64);
            put_size(out, a.byte_len() as u64);
            put_size(out, a.leading_zeros() as u64);
            put_size(out, a.wrapping_to_u64());
            let limbs = a.into_limbs();
            for limb in limbs {
                put_size(out, limb);
            }
            put_number(out, U256::from_limbs(limbs));
            put(out, &U256::from_le_bytes(a.to_le_bytes()).to_le_bytes());
        } else {
            let n = a.wrapping_to_u64();
            put_number(out, U256::from(n));
            put_number(out, U256::from(n % 2 == 1));
        }
        return list;
    }
    if kind == b't' {
        let base = last[0] as u64;
        if base >= 2 && base <= 36 {
            put(out, a.to_str_radix(base).as_bytes());
        }
        return list;
    }
    if kind == b'b' {
        let i = size(last);
        put_flag(out, a.bit(i));
        match a.checked_byte(i) {
            Some(byte) => {
                put_flag(out, i < 32 && byte == a.byte(i));
                put(out, &[byte]);
            }
            None => {
                put_flag(out, false);
                put(out, &[0]);
            }
        }
        return list;
    }
    if kind == b'<' {
        let i = size(last);
        put_all(out, a.overflowing_shl(i), a.checked_shl(i));
        put_number(out, a.wrapping_shl(i));
        put_number(out, a << i);
        return list;
    }
    if kind == b'>' {
        let i = size(last);
        put_all(out, a.overflowing_shr(i), a.checked_shr(i));
        put_number(out, a.wrapping_shr(i));
        put_number(out, a >> i);
        put_number(out, a.arithmetic_shr(i));
        return list;
    }
    let b = number(&words[1]);
    let m = number(last);
    if kind == b'a' {
        put_all(out, a.overflowing_add(b), a.checked_add(b));
        put_number(out, a.saturating_add(b));
        put_number(out, if a.wrapping_add(b) == a + b { a + b } else { U256::ZERO });
    } else if kind == b's' {
        put_all(out, a.overflowing_sub(b), a.checked_sub(b));
        put_number(out, a.saturating_sub(b));
        put_number(out, if a.wrapping_sub(b) == a - b { a - b } else { U256::ZERO });
        put_number(out, a.abs_diff(b));
    } else if kind == b'm' {
        put_all(out, a.overflowing_mul(b), a.checked_mul(b));
        put_number(out, a.saturating_mul(b));
        put_number(out, if a.wrapping_mul(b) == a * b { a * b } else { U256::ZERO });
    } else if kind == b'd' {
        put_option(out, a.checked_div(b));
        put_option(out, a.checked_rem(b));
        if U256::ZERO.is_below(b) {
            let (q, r) = a.div_rem(b);
            put_number(out, q);
            put_number(out, r);
            put_number(out, a.div_ceil(b));
        }
    } else if kind == b'c' {
        let order = match a.cmp(&b) {
            Ordering::Less => 0,
            Ordering::Equal => 1,
            Ordering::Greater => 2,
        };
        put(out, &[order]);
        put_flag(out, a == b);
        put_number(out, a & b);
        put_number(out, a | b);
        put_number(out, a ^ b);
    } else if kind == b'r' {
        put_number(out, a.reduce_mod(m));
        put_number(out, a.add_mod(b, m));
        put_number(out, a.mul_mod(b, m));
    } else if kind == b'e' {
        put_number(out, a.pow_mod(b, m));
    } else if kind == b'p' {
        put_number(out, a.wrapping_pow(b));
    } else if kind == b'w' {
        let (low, high) = a.widening_mul(b);
        put_number(out, low);
        put_number(out, high);
    } else if kind == b'v' {
        if a.is_below(m) {
            let (q, r) = ruint::divide_wide(a, b, m);
            put_number(out, q);
            put_number(out, r);
        }
    } else {
        put_number(out, a.sdiv(b));
        put_number(out, a.smod(b));
        put_number(out, a.sign_extend(m));
        put_flag(out, a.is_below_signed(b));
    }
    list
}

// The bytes that a word of the file spells in hexadecimal digits. `-` is none.
fn bytes(word: &[u8]) -> Vec<u8> {
    let mut list = Vec::new();
    let mut i = 0;
    while i + 1 < word.len() {
        list.push(digit(word[i]) * 16 + digit(word[i + 1]));
        i += 2;
    }
    list
}

fn digit(c: u8) -> u8 {
    if c <= b'9' { c - b'0' } else { c - b'a' + 10 }
}

// Writes bytes as the file does.
fn put(out: &mut Vec<u8>, bytes: &[u8]) {
    if !out.is_empty() {
        out.push(b' ');
    }
    if bytes.is_empty() {
        out.push(b'-');
    }
    for &b in bytes {
        out.push(b"0123456789abcdef"[(b / 16) as usize]);
        out.push(b"0123456789abcdef"[(b % 16) as usize]);
    }
}

fn put_flag(out: &mut Vec<u8>, flag: bool) {
    put(out, &[flag as u8]);
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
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
    let mut from = 0;
    while from < data.len() {
        let start = from;
        let kind = data[from];
        let mut words: Vec<Vec<u8>> = Vec::new();
        from += 2;
        while data[from] != b'=' {
            let first = from;
            while data[from] != b' ' {
                from += 1;
            }
            words.push(bytes(&data[first..from]));
            from += 1;
        }
        let first = from + 2;
        while data[from] != b'\n' {
            from += 1;
        }
        let out = answer(kind, &words);
        if out.as_slice() == &data[first..from] {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", start);
        }
        from += 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed == 0 {
        std::process::exit(1);
    }
}
