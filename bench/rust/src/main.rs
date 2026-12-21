// Copyright 2026 The ruint-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use ruint::aliases::U256;

#[path = "../../src/times.rs"]
mod times;

fn main() {
    times::all();
    times::texts(|text| U256::from_str_radix(text, 10).unwrap(), |a| a.to_string());
}
