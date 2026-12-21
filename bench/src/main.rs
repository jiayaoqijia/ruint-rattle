// Copyright 2026 The ruint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use ruint::U256;

mod times;

fn main() {
    times::all();
    times::texts(
        |text| match U256::from_str_radix(text, 10) {
            Some(a) => a,
            None => U256::ZERO,
        },
        |a| a.to_str_radix(10),
    );
}
