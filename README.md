<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">ruint-rattle</h1>

<p align="center">
  <strong>Unsigned integers of 256 bits, proved correct</strong>
  <br />
  <code>U256</code> of the Rust crate <a href="https://github.com/alloy-rs/ruint"><code>ruint</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20ruint%201.21.1-74%2C214%20cases-blue" alt="tested against ruint 1.21.1: 74,214 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/alloy-rs/ruint"><img src="https://img.shields.io/badge/port%20of-ruint-dea584?logo=rust&amp;logoColor=white" alt="port of: ruint" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and nobody has
> audited this code for security. It doesn't run in constant time, so don't use it with real secrets. The interface may
> change without notice.

> [!IMPORTANT]
> **Only `U256` is here.** The Rust crate has `Uint<BITS, LIMBS>` for every width, and the other widths are missing,
> `U128` and `U512` among them. So are `/` and `%`, roots, logarithms, inverses, `gcd`, `Display` and the crate's
> support for other libraries. See [what is missing](#what-is-missing).
>
> **Tested, and not proved:** that the results are those of the Rust crate, and that `Hash` fits `==`.

256 bits is the size of the numbers in Ethereum, and of the keys and hashes in much of today's cryptography. This
library adds, multiplies, divides and shifts them, raises them to powers, computes modulo any number, and reads and
writes them as bytes and as text. Each contract says which whole number comes out, and what happens where the result
doesn't fit in 256 bits. Each build proves that for all inputs.

```rust
let a = U256::from(7u64);
assert!(a.pow(U256::from(100u64)).to_str_radix(16).len() == 64);
assert!(U256::MAX.checked_add(U256::ONE).is_none());
assert!(U256::MAX.wrapping_add(a) == U256::from(6u64));

let (q, r) = U256::MAX.div_rem(a);
assert!(q * a + r == U256::MAX);
assert!(U256::MAX.mul_mod(U256::MAX, a) == U256::from(1u64));

let supply = U256::from_str_radix("1_000_000_000_000_000_000_000", 10).unwrap();
assert!(supply.bit_len() == 70);
assert!(supply.to_str_radix(16) == "3635c9adc5dea00000");
```

| Claim | Basis |
|:--|:--|
| Each operation gives the number that the definition gives, on whole numbers without a limit and then cut to 256 bits | **Proved**, for all inputs |
| `checked_`, `overflowing_` and `saturating_` functions notice exactly the results that don't fit | **Proved**, for all inputs |
| Nothing panics and every call ends, if a divisor isn't 0 where the contract asks for that | **Proved** |
| The results are those of the Rust crate | **Tested**, in 74,214 cases |
| How fast it is beside the Rust crate. See [below](#benchmarks) | **Measured**, on one machine |

**Related work.** The arithmetic here comes from
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7/word), where it is
the arithmetic of Ethereum's machine. Others have 256-bit numbers in Rattle too:

- [joshuaTTL/evm-rattle](https://github.com/joshuaTTL/evm-rattle/tree/1d129db617c9990e59bea24f4829e3adf5fc7452/u256) has
  a `u256` with contracts for each arithmetic opcode of that machine.
- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/bigint)
  has a `U256` in its `bigint` that adds, subtracts, multiplies by 64 bits, and reads and writes bytes.
- [num-bigint-rattle](https://github.com/jiayaoqijia/num-bigint-rattle) has whole numbers without a limit.

This one adds the names and the edge cases of the Rust crate, and was tested against it. No code comes from the last
three.

## Features

- **Proved from the definition**: a `U256` is a number in every contract, and nobody has to think of its four digits.
- **Every way to overflow**: wrapping, checked, saturating and overflowing functions, each with an exact contract.
- **Remainders of large products.** `mul_mod` and `add_mod` don't lose the bits above 256, and take any modulus.
- **Text in every base from 2 to 36**, in both directions.
- **More than the crate has**: signed division, a signed comparison and sign extension, as Ethereum's machine has them,
  and the division of 512 bits by 256.
- **No `unsafe`** and no axiom.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as
`bazel`. Rattle has no package manager and no binary release, so build its compiler from source first. That takes four
to six hours, needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/ruint-rattle.git
cd ruint-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/ruint.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/ruint.txt
```

The first build also checks the proofs of Rattle's standard library. On a machine with 32 cores that others were using
too, `bazel build //...` took 17 minutes for a fresh clone, and most of that was the standard library.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "ruint_rattle")
local_path_override(module_name = "ruint_rattle", path = "../ruint-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@ruint_rattle//ruint",
    ],
)
```

A constant of type `U256` in your own crate, such as `const LIMIT: U256 = U256::from_u64(1000);`, needs the line
`const_eval = True` in its target.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. This is a part of the definition
that the contracts rest on, from [`ruint/specs/Lib.antt`](ruint/specs/Lib.antt). `/` and `%` round down, and `cond`
chooses by a test:

```
add a b = (a + b) % 2 ^ 256
sub a b = (a + 2 ^ 256 - b) % 2 ^ 256
mul a b = a * b % 2 ^ 256
exp a b = a ^ b % 2 ^ 256

mul_mod a b m = cond (eqb m 0) 0 (a * b % m)
pow_mod a e m = cond (eqb m 0) 0 (a ^ e % m)

shl s x = x * 2 ^ s % 2 ^ 256
shr s x = x / 2 ^ s
```

A contract refers to it, or says the number itself:

```
pub fn checked_mul(self, rhs: U256) -> Option<U256>
    ensures { result ≡ cond (ltb (self * rhs) (2 ^ 256)) (Some (self * rhs)) None }
```

```mermaid
flowchart LR
    src["<b>ruint/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>ruint/specs</b><br/>what a number is"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>ruint/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `wrapping_add`, `_sub`, `_mul`, `_neg`, `_pow` and `+`, `-`, `*` | The number of whole-number arithmetic, modulo 2^256 |
| `checked_…` | `Some` of the exact result if it fits, and `None` if it doesn't |
| `saturating_…` | The exact result, or the nearest number that fits |
| `overflowing_…` | The wrapped result, and whether the exact one is another number |
| `div_rem`, `wrapping_div`, `wrapping_rem`, `div_ceil` | The quotient and the remainder, for a divisor that isn't 0. The caller proves that it isn't |
| `checked_div`, `checked_rem` | The same, and `None` for 0 |
| `reduce_mod`, `add_mod`, `mul_mod`, `pow_mod` | The exact number modulo the modulus, and 0 for the modulus 0 |
| Shifts | Multiplying by 2^n or dividing by it, for every n. `overflowing_` and `checked_` notice each bit that is lost |
| `bit`, `byte`, `bit_len`, `byte_len`, `leading_zeros` | The digits of the number and how many it has |
| Bytes in both orders, `into_limbs`, `from_limbs` | The digits in base 256 and 2^64 |
| `from_str_radix` | The number if every character is a digit of the base or `_` and the number fits, and else `None` |
| `to_str_radix` | The digits of the number, without zeros in front |
| `==`, `<`, `cmp` | The same as for numbers |
| `sdiv`, `smod`, `sar`, `sign_extend`, `is_below_signed` | The operations of Ethereum's machine, in two's complement |

Two bugs that the Rust crate had can't be here. Before version 1.20.0, its shifts could report a wrong overflow, and
took the amount of a shift modulo 2^32 ([RUSTSEC-2026-0220](https://rustsec.org/advisories/RUSTSEC-2026-0220.html)). The
contracts of the shifts here hold for every amount. Before version 1.17.1, a function of the crate that isn't marked
`unsafe` could be called so that the behaviour is undefined
([RUSTSEC-2025-0137](https://rustsec.org/advisories/RUSTSEC-2025-0137.html)). This library has no `unsafe` code. The
tests compare with 1.21.1, which has neither bug.

### What is not proved

- That `Hash` gives the same for equal numbers is part of the contract of the trait. No test looks at a hash.
- The division guesses each digit from the highest ones, and corrects the guess until it fits. The result is proved. How
  good the guesses are isn't, so nothing is proved about how often it corrects one.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you want.
  They are the part to review: the ones in [`uint.rt`](ruint/src/uint.rt) and beside it, and the
  [definition](ruint/specs/Lib.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the standard
  library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that it
  has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and definitions | Proofs |
|--:|--:|--:|
| 894 | 277 | 1,141 |

Most of the arithmetic was proved already, in evm-rattle. New here are the functions with the names of the crate, the
text in any base, and their proofs.

## Design

A `U256` is four digits of 64 bits. A ghost model says which number they stand for, so that contracts speak of numbers:

```mermaid
flowchart TB
    api["the names of the Rust crate<br/><code>uint.rt</code>, <code>operators.rt</code>, <code>text.rt</code>"]
    signed["signed operations<br/><code>signed.rt</code>"]
    powers["powers<br/><code>powers.rt</code>"]
    division["division<br/><code>division.rt</code>"]
    bits["bits and bytes<br/><code>bits.rt</code>, <code>bytes.rt</code>"]
    word["four digits: +, -, *, comparisons<br/><code>lib.rt</code>, <code>keys.rt</code>"]
    api --> powers
    api --> division
    api --> bits
    signed --> division
    signed --> bits
    powers --> division
    division --> word
    bits --> word
    classDef part fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    class api,signed,powers,division,bits,word part
```

- **Division** finds one digit of 64 bits at a time. It guesses it from the highest digits and the reciprocal of the
  divisor, as Möller and Granlund describe, and then adds or takes away the divisor until the remainder fits.
- **`mul_mod`** divides the whole product of 512 bits. `pow_mod` and `wrapping_pow` go through the bits of the exponent.
- **Text** is written with one division for each digit, which is simple and slow.

## API

| Part | Available |
|:--|:--|
| Constants | `ZERO`, `ONE`, `MIN`, `MAX`, `BITS`, `BYTES`, `LIMBS` |
| Making one | `from_limbs`, `from` a `u64` or a `bool`, `from_be_bytes`, `from_le_bytes`, `try_from_be_slice`, `from_str_radix` |
| Reading one | `into_limbs`, `wrapping_to_u64`, `to_be_bytes`, `to_le_bytes`, `to_str_radix`, `is_zero` |
| Arithmetic | `wrapping_`, `checked_`, `saturating_` and `overflowing_` for `add`, `sub` and `mul`, the first two and the last for `neg`, `abs_diff`, `wrapping_pow`, `pow` |
| Division | `div_rem`, `wrapping_div`, `wrapping_rem`, `checked_div`, `checked_rem`, `div_ceil` |
| All 512 bits of a product | `widening_mul` |
| Modulo a number | `reduce_mod`, `add_mod`, `mul_mod`, `pow_mod` |
| Bits | `bit`, `byte`, `checked_byte`, `bit_len`, `byte_len`, `leading_zeros`, `wrapping_`, `checked_` and `overflowing_` for `shl` and `shr`, `arithmetic_shr` |
| Operators | `+`, `-`, `*`, `&`, `\|`, `^`, `!`, `<<`, `>>`, `==`, `<` and the like |
| Traits | `Clone`, `Copy`, `PartialEq`, `Eq`, `PartialOrd`, `Ord`, `Hash`, `From<u64>`, `From<bool>` |
| Not in the Rust crate | `div` and `rem` that give 0 for a divisor of 0, `sdiv`, `smod`, `sar`, `sign_extend`, `is_below_signed`, `divide_wide`, `read`, `read_padded`, `write` |

### What is missing

- **Every other width**: `Uint<BITS, LIMBS>` and its aliases, and `Bits`.
- `/`, `%` and the operators that assign, such as `+=`. Use `wrapping_div` or `checked_div`.
- `inv_mod`, `inv_ring`, `gcd`, `lcm`, `root`, `log`, `mul_redc` and `square_redc`.
- `overflowing_pow`, `checked_pow`, `saturating_pow` and the `strict_` functions.
- `count_ones`, `trailing_zeros`, `rotate_left`, `set_bit`, `reverse_bits`, `is_power_of_two`, `next_multiple_of`.
- `Display`, `LowerHex`, `FromStr`, the macro `uint!`, digits as an iterator (`to_base_le`), and bases from 37 to 64.
- The conversions from and to other integers and floats, but for those in the table.
- The support for `serde`, `rand`, `num-traits` and other crates, and a `no_std` build.

### What differs from the Rust crate

- **A divisor of 0** makes the Rust crate panic. Here `div_rem`, `wrapping_div`, `wrapping_rem` and `div_ceil` ask the
  caller for a proof that the divisor isn't 0. `checked_div` needs none.
- **`byte(index)`** asks in the same way for an index below 32.
- **`from_str_radix` gives an `Option`** and not a `Result`, so it doesn't say why there is no number.
- **`to_str_radix`** isn't in the crate, which has `Display` and the formats for bases 2, 8 and 16.
- **`widening_mul`** gives two `U256`, the low half and the high one, since there is no `U512` here.
- **`wrapping_to_u64()`** stands for `wrapping_to::<u64>()`.
- **`to_be_bytes()`** has no parameter for the length, so write it without `::<32>`.

## Use it with an AI model

[`skills/ruint-rattle`](skills/ruint-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/ruint-rattle
/plugin install ruint-rattle@ruint-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/ruint-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read an amount in decimal from the command line, take 2.5 % of it, and prove that no digit gets lost.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`ruint/src`](ruint/src) | The code, with its contracts |
| [`ruint/specs`](ruint/specs) | The definitions, and lemmas about bytes |
| [`ruint/proofs`](ruint/proofs) | The proofs |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays 74,214 cases, and compares each with what the Rust crate 1.21.1 gave. They cover every
function that both have, but for `Hash`. The numbers are random with every length in bits, and many are close to 0, to
2^256 or to a power of 2. For the signed operations, which the Rust crate doesn't have, the answers come from
`num-bigint`, and for the division of 512 bits from the crate's `Uint<512, 8>`. The [quickstart](#quickstart) has the
commands.

<details>
<summary><b>Twenty-two planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- the carry into the third digit is lost when adding
- the borrow into the highest digit is lost when subtracting
- `checked_add` gives the wrapped sum
- `saturating_mul` gives the low word
- a step of the division leaves a remainder that isn't below the divisor
- a step of the division takes a guess that is one too large
- `add_mod` forgets the bit above 256
- `pow_mod` gives 1 for an exponent of 0 and a modulus of 1
- `div_ceil` adds 1 to an exact quotient
- `bit` looks at bit 256
- `shift_right` has no case for whole digits
- `to_le_bytes` writes the highest byte first
- `from_str_radix` takes the digit that is the base itself
- `from_str_radix` wraps a number that is too large
- `try_from_be_slice` takes 33 bytes
- `cmp` gives Greater for a smaller number
- `byte_len` rounds down
- `overflowing_shr` reports a shift that loses nothing
- a shift to the left by 256 and more changes nothing
- `to_str_radix` goes on with the remainder
- `sign_extend` takes one byte more
- `sdiv` never gives a negative number

For each, a contract stayed open or a proof failed over the wrong value. Four more were refused as well, but they aren't
listed: there the build stopped because a proof names a step that the bug had removed or renamed, and that alone says
nothing about a contract.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `ruint` 1.21.1, compiled by rustc 1.97 with LTO. Rattle always assumes an
x86-64-v3 processor, and the last column lets rustc assume it too.

| Call | This library | Rust | Rust with AVX2 and BMI2 |
|:--|--:|--:|--:|
| `wrapping_add` | 3.42 ns | **1.97 ns** | 5.39 ns |
| `wrapping_mul` | 8.08 ns | **6.93 ns** | 9.41 ns |
| `overflowing_mul` | 8.07 ns | 6.64 ns | **6.27 ns** |
| `checked_div`, by 4 digits | 36.0 ns | 27.0 ns | **24.3 ns** |
| `checked_rem`, by 2 digits | 90.2 ns | **70.6 ns** | 73.8 ns |
| `checked_rem`, by 1 digit | **101 ns** | 127 ns | 120 ns |
| `add_mod` | 71.7 ns | 51.7 ns | **50.0 ns** |
| `mul_mod` | 139 ns | 112 ns | **108 ns** |
| `pow_mod` | 65.1 µs | 44.0 µs | **42.4 µs** |
| `wrapping_shl` | 5.57 ns | **4.49 ns** | 5.13 ns |
| bytes, there and back | 4.03 ns | 1.31 ns | **1.07 ns** |
| as decimal text | 7.32 µs | 585 ns | **583 ns** |
| from decimal text | 302 ns | **122 ns** | 135 ns |

The Rust crate is faster in all rows but the one where the divisor has one digit. It mostly takes about two thirds to
nine tenths of the time. The gap is larger for bytes, and by far the largest for writing decimal text, where each digit
is a whole division here.

These are the best of many runs on a shared cloud machine (Intel Xeon at 2.2 GHz) where other work was running, so small
differences mean little. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I use it for keys and other secrets?

No. Division, powers and comparisons take a time that depends on the numbers. The Rust crate isn't made for secrets
either.

### Why is only `U256` here?

The code comes from an Ethereum machine that needs no other width. A `Uint` for all widths needs loops over the digits
and proofs by induction, so it would be another library.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `ruint` there.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None is
listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //ruint:ruint.dev` is faster than a build and lists the goals
that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine before
it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/ruint-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

ruint-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The code comes from
[evm-rattle](https://github.com/jiayaoqijia/evm-rattle/tree/bce29775f6f12dc9f1b207d9915d56b1e7da2fa7), commit
`bce29775f6f12dc9f1b207d9915d56b1e7da2fa7`, by the same author and under the same license. It is the package `word`
there. The division, the powers, the signed operations, the bytes and most of the bits are unchanged but for names. The
functions of the crate in `uint.rt`, the traits in `operators.rt`, the text in `text.rt` and their proofs are new.

The interface follows [`ruint`](https://github.com/alloy-rs/ruint), copyright (c) 2022 Remco Bloemen, which is under the
MIT license. Its authors have no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
