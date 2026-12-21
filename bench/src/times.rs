// Copyright 2026 The ruint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the arithmetic. This file also compiles against the Rust crate `ruint`, with which it compares: see README.md.

use crate::U256;
use std::hint::black_box;
use std::time::Instant;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.state ^ (self.state >> 32)
    }

    fn number(&mut self) -> U256 {
        U256::from_limbs([self.next(), self.next(), self.next(), self.next()])
    }
}

const RUNS: usize = 9;
const COUNT: usize = 256;

fn report(name: &str, best: u64, calls: usize) {
    let hundredths = best * 100 / calls as u64;
    println!("{:<28} {:>7}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

// One call for each three numbers of the list, again and again. The results are added up, so that none is left out.
fn time<F: Fn(U256, U256, U256) -> U256>(name: &str, list: &Vec<U256>, rounds: usize, f: F) {
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            let list = black_box(list);
            let mut all = U256::ZERO;
            let mut i = 0;
            while i + 2 < COUNT {
                all = all ^ f(list[i], list[i + 1], list[i + 2]);
                i += 1;
            }
            black_box(all);
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report(name, best, rounds * (COUNT - 2));
}

fn numbers() -> Vec<U256> {
    let mut random = Random { state: 20261221 };
    let mut list = Vec::new();
    for _ in 0..COUNT {
        list.push(random.number());
    }
    list
}

pub fn all() {
    let list = numbers();
    time("wrapping_add", &list, 20000, |a, b, _| a.wrapping_add(b));
    time("wrapping_mul", &list, 20000, |a, b, _| a.wrapping_mul(b));
    time("overflowing_mul", &list, 10000, |a, b, _| a.overflowing_mul(b).0);
    time("checked_div, by 4 digits", &list, 1000, |a, b, _| a.checked_div(b).unwrap_or(U256::ZERO));
    time("checked_rem, by 2 digits", &list, 1000, |a, b, _| a.checked_rem(b.wrapping_shr(128)).unwrap_or(a));
    time("checked_rem, by 1 digit", &list, 1000, |a, b, _| a.checked_rem(b.wrapping_shr(192)).unwrap_or(a));
    time("add_mod", &list, 1000, |a, b, m| a.add_mod(b, m));
    time("mul_mod", &list, 1000, |a, b, m| a.mul_mod(b, m));
    time("pow_mod", &list, 4, |a, b, m| a.pow_mod(b, m));
    time("wrapping_shl", &list, 10000, |a, b, _| a.wrapping_shl(b.wrapping_to_u64_like()));
    time("bytes, there and back", &list, 10000, |a, _, _| {
        let bytes: [u8; 32] = a.to_be_bytes();
        U256::from_be_bytes(bytes)
    });
}

trait Lowest {
    fn wrapping_to_u64_like(&self) -> usize;
}

impl Lowest for U256 {
    fn wrapping_to_u64_like(&self) -> usize {
        (self.into_limbs()[0] % 256) as usize
    }
}

// Reading and writing decimal text, for which the two have other names
pub fn texts<R: Fn(&str) -> U256, S: Fn(U256) -> String>(read: R, show: S) {
    let list = numbers();
    let mut texts = Vec::new();
    for &a in &list {
        texts.push(show(a));
    }
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..10 {
            for &a in &list {
                black_box(show(black_box(a)));
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("as decimal text", best, 10 * COUNT);
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..10 {
            for text in &texts {
                black_box(read(black_box(text)));
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("from decimal text", best, 10 * COUNT);
}
