---
name: ruint-rattle
description: "Use ruint-rattle, proved 256-bit unsigned integers for Rattle. Use when Rattle code (.rt files) needs numbers of up to 256 bits, such as amounts, hashes or numbers modulo another, when porting Rust code that uses `ruint`, `alloy_primitives::U256` or `primitive_types::U256`, or when a proof has to say what such arithmetic gives."
license: GPL-3.0-only
---

# ruint-rattle

Unsigned integers of 256 bits with the names of the Rust crate `ruint`. The contracts are proved, so your own proofs can
build on them.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `ruint-rattle`. If there is none, clone `https://github.com/jiayaoqijia/ruint-rattle.git`
   beside the project.
2. Add the lines below to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.
3. Add `"@ruint_rattle//ruint"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "ruint_rattle")
local_path_override(module_name = "ruint_rattle", path = "../ruint-rattle")
```

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use ruint::U256;

let a = U256::from(7u64);                                 // from a u64 or a bool
let b = U256::from_str_radix("1_000", 10).unwrap();       // bases 2 to 36
let sum = a + b;                                          // wraps, and so do - and *
let exact = a.checked_mul(b);                             // None if it doesn't fit
let (q, r) = b.div_rem(a);                                // asks for a proof of 0 < a
let safe = b.checked_div(a);                              // None for a divisor of 0
let m = a.mul_mod(b, U256::MAX);                          // all 512 bits count
let text = q.to_str_radix(16);                            // lower case, without 0x
let bytes: [u8; 32] = sum.to_be_bytes();
```

- **Only `U256` is here.** There is no `Uint<BITS, LIMBS>`, no `U512` and no signed type.
- **There is no `/` and no `%`.** Use `wrapping_div`, `wrapping_rem` or `div_rem` where the divisor can't be 0, and
  `checked_div` or `checked_rem` otherwise. `div` and `rem` give 0 for a divisor of 0.
- **There is no `Display`.** Print `x.to_str_radix(10)`.
- **`+`, `-` and `*` wrap** and never panic, as in the Rust crate. Use the `checked_` functions for amounts.
- **`from_str_radix` gives an `Option`.** It skips `_`, takes no `0x` and no sign, and reads an empty text as 0.
- **A `const` of type `U256`** in your crate needs `const_eval = True` in its target.
- **It isn't for secrets**, since the time depends on the numbers.

## Prove with it

In a contract, a `U256` is the number that it stands for, a `ℕ`. Write `x < 100` and `x + y`, and not its digits. The
default tactic of Rattle proves most uses:

```rattle
/// `points` ten-thousandths of an amount, rounded down. It is `None` if the product is too large for 256 bits.
#[total]
pub fn share(amount: U256, points: U256) -> Option<U256>
    ensures { result ≡ cond (ltb (amount * points) (2 ^ 256)) (Some (amount * points / 10000)) None }
```

`Rattle.ruint.specs` has the definitions:

| Word | Meaning |
|:--|:--|
| `add`, `sub`, `mul`, `exp`, `negate` | Arithmetic modulo 2^256 |
| `div`, `rem`, `add_mod`, `mul_mod`, `pow_mod` | With 0 for a divisor or a modulus of 0 |
| `shl s x`, `shr s x`, `bit_length`, `byte_length` | Bits. The amount of a shift comes first |
| `reading radix 0 text`, `within_256` | What `from_str_radix` reads |
| `sdiv`, `smod`, `sar`, `slt`, `sign_extend` | Two's complement |

- That a `U256` is below 2^256 is known of each variable of the type.
- For `0 < x`, test `U256::ZERO.is_below(x)` or `x.is_zero()`. A test `U256::ZERO < x` is harder to use in a proof.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which can take half an hour.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
