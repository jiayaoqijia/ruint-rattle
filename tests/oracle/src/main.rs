// Copyright 2026 The ruint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `ruint` 1.21.1.
//!
//! A case is a line `KIND WORD … = WORD …`. Before the `=` are the arguments, and after it is what comes out. A word is a
//! list of bytes in hexadecimal digits, and `-` is an empty one. A flag is `00` or `01`. The kinds are:
//!
//! - `a`, `s`, `m`: a + b, a - b and a * b. The results are those of `overflowing_…`, `checked_…`, `saturating_…` and
//!   `wrapping_…`, and for `s` also of `abs_diff`. An `Option` is a flag and then the number, or 0.
//! - `n`: `overflowing_neg`, `checked_neg` and `!`
//! - `d`: `checked_div`, `checked_rem`, and for a divisor other than 0 also `div_rem` and `div_ceil`
//! - `r`: `reduce_mod`, `add_mod` and `mul_mod`, and `e`: `pow_mod`
//! - `p`: `wrapping_pow`
//! - `c`: `cmp` as 0, 1 or 2, `==`, and `&`, `|` and `^`
//! - `l`: `bit_len`, `byte_len`, `leading_zeros`, the lowest 64 bits, the limbs, and the bytes in both orders
//! - `b`: `bit`, `checked_byte`
//! - `<` and `>`: the shifts, `overflowing_…`, `checked_…`, `wrapping_…` and the operator, and for `>` also
//!   `arithmetic_shr`
//! - `t`: a number and a base, and the text. `f`: a text and a base, and the number
//! - `y`: `try_from_be_slice`
//! - `u`: `from` a `u64` and a `bool`
//! - `w`: a * b with all 512 bits, and `v`: high * 2^256 + low by d, which `Uint<512, 8>` gives
//! - `x`: the signed operations of Ethereum's machine, which the Rust crate doesn't have: `sdiv`, `smod`, `sign_extend`
//!   and `is_below_signed`. The answers come from the crate `num-bigint`.

use num_bigint::{BigInt, Sign};
use ruint::Uint;
use ruint::aliases::{U256, U512};
use std::cmp::Ordering;
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
}

impl Random {
    /// A digit of 64 bits, and often one where a carry or a guess at a quotient can go wrong
    fn digit(&mut self) -> u64 {
        match self.below(12) {
            0 | 1 => 0,
            2 => 1,
            3 | 4 => u64::MAX,
            5 => u64::MAX - 1,
            6 => 1 << 63,
            7 => (1 << 63) - 1,
            8 => 1 << self.below(64),
            _ => self.next(),
        }
    }

    fn number(&mut self) -> U256 {
        match self.below(8) {
            0 => U256::from(self.below(300)),
            1 => U256::from(self.next()) >> self.below(64),
            2 => U256::MAX - U256::from(self.below(300)),
            3 => U256::from_limbs([self.next(), self.next(), self.next(), self.next()]) >> self.below(256),
            4 => U256::from_limbs([self.next(), self.next(), self.next(), self.next()]),
            _ => U256::from_limbs([self.digit(), self.digit(), self.digit(), self.digit()]),
        }
    }

    /// A second number, which is often close to the first
    fn beside(&mut self, a: U256) -> U256 {
        match self.below(8) {
            0 => a,
            1 => a.wrapping_add(U256::from(1)),
            2 => a.wrapping_sub(U256::from(1)),
            3 => a >> (64 * self.below(4)),
            _ => self.number(),
        }
    }

    fn shift(&mut self) -> usize {
        match self.below(10) {
            0 => 64 * self.below(6),
            1 => 255 + self.below(3),
            2 => self.next() as usize,
            3 => usize::MAX,
            _ => self.below(300),
        }
    }
}

struct Cases {
    file: std::io::BufWriter<std::fs::File>,
    count: usize,
}

fn word(bytes: &[u8]) -> String {
    if bytes.is_empty() { "-".to_string() } else { bytes.iter().map(|b| format!("{b:02x}")).collect() }
}

impl Cases {
    fn write(&mut self, kind: char, arguments: &[&[u8]], results: &[Vec<u8>]) {
        let left: Vec<String> = arguments.iter().map(|it| word(it)).collect();
        let right: Vec<String> = results.iter().map(|it| word(it)).collect();
        writeln!(self.file, "{kind} {} = {}", left.join(" "), right.join(" ")).unwrap();
        self.count += 1;
    }
}

fn be(a: U256) -> Vec<u8> {
    a.to_be_bytes::<32>().to_vec()
}

fn flag(it: bool) -> Vec<u8> {
    vec![it as u8]
}

fn size(it: usize) -> Vec<u8> {
    (it as u64).to_be_bytes().to_vec()
}

fn option(it: Option<U256>) -> [Vec<u8>; 2] {
    [flag(it.is_some()), be(it.unwrap_or(U256::ZERO))]
}

/// What Ethereum's machine takes a word for: a number from -2^255 to 2^255 - 1
fn signed(a: U256) -> BigInt {
    let n = BigInt::from_bytes_be(Sign::Plus, &be(a));
    if a.bit(255) { n - (BigInt::from(1) << 256) } else { n }
}

fn word_of(n: BigInt) -> Vec<u8> {
    let whole: BigInt = BigInt::from(1) << 256;
    let n = ((n % &whole) + &whole) % &whole;
    let bytes = n.to_bytes_be().1;
    let mut list = vec![0; 32 - bytes.len().min(32)];
    list.extend_from_slice(&bytes);
    list
}

fn text(a: U256, base: u64) -> Vec<u8> {
    let list: Vec<u8> = a.to_base_be(base).map(|d| b"0123456789abcdefghijklmnopqrstuvwxyz"[d as usize]).collect();
    let list = if list.is_empty() { b"0".to_vec() } else { list };
    let known = match base {
        2 => format!("{a:b}"),
        8 => format!("{a:o}"),
        10 => format!("{a}"),
        16 => format!("{a:x}"),
        _ => return list,
    };
    assert!(known.as_bytes() == list);
    list
}

fn numbers(cases: &mut Cases, random: &mut Random) {
    let a = random.number();
    let b = random.beside(a);
    let m = random.beside(b);
    let (x, y, z) = (be(a), be(b), be(m));

    let (sum, over) = a.overflowing_add(b);
    let [some, value] = option(a.checked_add(b));
    let all = [be(sum), flag(over), some, value, be(a.saturating_add(b)), be(a.wrapping_add(b))];
    cases.write('a', &[&x, &y], &all);
    let (difference, under) = a.overflowing_sub(b);
    let [some, value] = option(a.checked_sub(b));
    let last = [be(a.saturating_sub(b)), be(a.wrapping_sub(b)), be(a.abs_diff(b))];
    cases.write('s', &[&x, &y], &[vec![be(difference), flag(under), some, value], last.to_vec()].concat());
    let (product, over) = a.overflowing_mul(b);
    let [some, value] = option(a.checked_mul(b));
    let all = [be(product), flag(over), some, value, be(a.saturating_mul(b)), be(a.wrapping_mul(b))];
    cases.write('m', &[&x, &y], &all);
    let (negative, some_a) = a.overflowing_neg();
    let [some, value] = option(a.checked_neg());
    cases.write('n', &[&x], &[be(negative), flag(some_a), some, value, be(!a)]);

    let mut all = [option(a.checked_div(b)), option(a.checked_rem(b))].concat();
    if b != U256::ZERO {
        let (q, r) = a.div_rem(b);
        all.extend([be(q), be(r), be(a.div_ceil(b))]);
    }
    cases.write('d', &[&x, &y], &all);
    cases.write('r', &[&x, &y, &z], &[be(a.reduce_mod(m)), be(a.add_mod(b, m)), be(a.mul_mod(b, m))]);
    let order = match a.cmp(&b) {
        Ordering::Less => 0,
        Ordering::Equal => 1,
        Ordering::Greater => 2,
    };
    cases.write('c', &[&x, &y], &[vec![order], flag(a == b), be(a & b), be(a | b), be(a ^ b)]);
    let mut all = vec![size(a.bit_len()), size(a.byte_len()), size(a.leading_zeros())];
    all.push(a.wrapping_to::<u64>().to_be_bytes().to_vec());
    all.extend(a.into_limbs().map(|it| it.to_be_bytes().to_vec()));
    all.extend([be(a), a.to_le_bytes::<32>().to_vec()]);
    cases.write('l', &[&x], &all);

    let i = random.shift();
    let (some, value) = if i < 32 { (true, a.byte(i)) } else { (false, 0) };
    cases.write('b', &[&x, &size(i)], &[flag(a.bit(i)), flag(some), vec![value]]);
    let (shifted, lost) = a.overflowing_shl(i);
    let [some, value] = option(a.checked_shl(i));
    cases.write('<', &[&x, &size(i)], &[be(shifted), flag(lost), some, value, be(a.wrapping_shl(i)), be(a << i)]);
    let (shifted, lost) = a.overflowing_shr(i);
    let [some, value] = option(a.checked_shr(i));
    let last = [be(a.wrapping_shr(i)), be(a >> i), be(a.arithmetic_shr(i))];
    cases.write('>', &[&x, &size(i)], &[vec![be(shifted), flag(lost), some, value], last.to_vec()].concat());

    let whole: U512 = a.widening_mul::<256, 4, 512, 8>(b);
    let limbs = whole.into_limbs();
    let part = |k: usize| be(U256::from_limbs([limbs[k], limbs[k + 1], limbs[k + 2], limbs[k + 3]]));
    cases.write('w', &[&x, &y], &[part(0), part(4)]);
    if m != U256::ZERO {
        let high = a % m;
        let whole: Uint<512, 8> = (U512::from(high) << 256) | U512::from(b);
        let (q, r) = whole.div_rem(U512::from(m));
        cases.write('v', &[&be(high), &y, &z], &[be(U256::from(q)), be(U256::from(r))]);
    }

    let (p, q) = (signed(a), signed(b));
    let zero = BigInt::from(0);
    let (quotient, rest) = if q == zero { (zero.clone(), zero) } else { (&p / &q, &p % &q) };
    let k = random.below(40);
    let bits = 8 * (k + 1);
    let longer = if k > 30 {
        a
    } else if a.bit(bits - 1) {
        a | (U256::MAX << bits)
    } else {
        a & !(U256::MAX << bits)
    };
    let all = [word_of(quotient), word_of(rest), be(longer), flag(p < q)];
    cases.write('x', &[&x, &y, &be(U256::from(k))], &all);
}

fn read(cases: &mut Cases, text: &str, base: u64) {
    let all = option(U256::from_str_radix(text, base).ok());
    cases.write('f', &[text.as_bytes(), &[base as u8]], &all);
}

fn texts(cases: &mut Cases, random: &mut Random) {
    let a = random.number();
    let base = match random.below(3) {
        0 => 10,
        1 => 16,
        _ => 2 + random.below(35) as u64,
    };
    let it = text(a, base);
    cases.write('t', &[&be(a), &[base as u8]], &[it.clone()]);
    let mut it = String::from_utf8(it).unwrap();
    if random.below(2) == 0 {
        it = it.to_uppercase();
    }
    if random.below(4) == 0 {
        it.insert(random.below(it.len() + 1), '_');
    }
    read(cases, &it, base);
    // One digit more, which is often too large
    it.insert(random.below(it.len() + 1), ['0', '1', 'z', '9'][random.below(4)]);
    read(cases, &it, base);
    // Any character
    let c = b" +-./:@G[`g{~0"[random.below(14)] as char;
    it.insert(random.below(it.len() + 1), c);
    read(cases, &it, base);
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    let file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut cases = Cases { file, count: 0 };
    let mut random = Random { state: 20261221 };
    for _ in 0..4000 {
        numbers(&mut cases, &mut random);
    }
    for _ in 0..3000 {
        texts(&mut cases, &mut random);
    }
    for base in 2..=36 {
        for a in [U256::MAX, U256::ZERO, U256::from(1), U256::from(base - 1), U256::from(base)] {
            let it = text(a, base);
            cases.write('t', &[&be(a), &[base as u8]], &[it.clone()]);
            read(&mut cases, std::str::from_utf8(&it).unwrap(), base);
        }
        read(&mut cases, "", base);
        read(&mut cases, "_", base);
        for c in 1..128u8 {
            read(&mut cases, std::str::from_utf8(&[c]).unwrap(), base);
        }
        // The first number that is too large
        let mut digits: Vec<u8> = U256::MAX.to_base_be(base).map(|d| d as u8).collect();
        for d in digits.iter_mut().rev() {
            *d = (*d + 1) % base as u8;
            if *d != 0 {
                break;
            }
        }
        if digits[0] == 0 {
            digits.insert(0, 1);
        }
        let it: String =
            digits.iter().map(|&d| b"0123456789abcdefghijklmnopqrstuvwxyz"[d as usize] as char).collect();
        read(&mut cases, &it, base);
    }
    for _ in 0..600 {
        let (a, b, m) = (random.number(), random.number(), random.number());
        cases.write('e', &[&be(a), &be(b), &be(m)], &[be(a.pow_mod(b, m))]);
        cases.write('p', &[&be(a), &be(b)], &[be(a.wrapping_pow(b))]);
    }
    for len in 0..70 {
        for zeros in [0, 1, len / 2, len] {
            let mut bytes = random.bytes(len);
            bytes[..zeros.min(len)].fill(0);
            cases.write('y', &[&bytes], &option(U256::try_from_be_slice(&bytes)));
        }
    }
    for n in [0, 1, u64::MAX, 20261221] {
        cases.write('u', &[&n.to_be_bytes()], &[be(U256::from(n)), be(U256::from(n % 2 == 1))]);
    }
    println!("{} cases in {}", cases.count, path);
}
