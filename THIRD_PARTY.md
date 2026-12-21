# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## evm-rattle

[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7) at commit
`bce29775f6f12dc9f1b207d9915d56b1e7da2fa7`, by the same author, under GPL-3.0. Its package `word` is the package `ruint`
here.

| Files in `ruint` | Changes |
|:--|:--|
| `src/keys.rt`, `src/powers.rt`, `src/bytes.rt`, `src/signed.rt` | None but the package's name |
| `src/division.rt` | One comment |
| `src/bits.rt` | `to_address` is now `low_160_bits`, and `byte` is `byte_from_high` |
| `src/lib.rt` | The comment at the top, and three lines that name the new files |
| `specs/Lemmas.antt`, `specs/Lemmas/`, `specs/Keys.antt`, `specs/Reading.antt` | None but the package's name |
| `specs/Lib.antt` | The part for the names of the Rust crate, at the end, is new |
| `proofs/Bytes.antt`, `proofs/Padded.antt`, `proofs/Numbers.antt`, `proofs/Impls.antt` | None but the package's name |
| `proofs/Lib.antt`, `proofs/Invariants.antt` | More for the new functions |
| `src/uint.rt`, `src/operators.rt`, `src/text.rt`, `specs/Text.antt`, `proofs/Uint.antt`, `proofs/Text.antt` | New |

The division there follows *Improved division by invariant integers* by Niels Möller and Torbjörn Granlund (2011), and
so it does here.

## The Rust crate `ruint`

[`ruint`](https://github.com/alloy-rs/ruint) 1.21.1 is copyright (c) 2022 Remco Bloemen, under the [MIT
license](licenses/ruint/LICENSE). The names of the functions in `src/uint.rt` are the crate's, with what each does. The
code is new. `tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it.

`tests/oracle` also uses [`num-bigint`](https://github.com/rust-num/num-bigint), for the signed operations.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
