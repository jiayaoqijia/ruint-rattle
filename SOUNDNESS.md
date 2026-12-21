# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Every operation gives the number that the definition gives.** That holds for all inputs. The contracts are in
[`ruint/src`](ruint/src), and the definitions in [`ruint/specs/Lib.antt`](ruint/specs/Lib.antt) and
[`Text.antt`](ruint/specs/Text.antt), on whole numbers without a limit.

**Results that don't fit are noticed exactly.** `checked_` gives `None`, `overflowing_` gives `true` and `saturating_`
gives the largest or the smallest number if the exact result is outside of 0 to 2^256 - 1, and only then. For `shr` that
means that a bit of 1 was lost.

**Text is read and written as numbers.** `from_str_radix` gives the number, or `None` if a character is no digit of the
base and no `_`, or if the number is too large. An empty text is 0.

**They never panic, and always end**, if the caller keeps the few `requires`: a divisor that isn't 0, an index below 32
and a base from 2 to 36. The build asks for a proof of them at each call.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- There is no `unsafe` here. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is the time independent of the data? | No. Don't use it for secrets |
| How often is a guessed digit of a quotient corrected? | The code around the guess corrects it whatever it is, and the result is proved. The [benchmarks](README.md#benchmarks) time some divisions |
| Do equal numbers have equal hashes? | The trait's contract asks for it, and it is proved from there. No test looks at a hash |
| Does it behave as the Rust crate does? | 74,214 cases give the same results. The contracts say nothing of the crate |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definition.** It is about 120 lines, and most are one short formula each.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new, and no person has read its kernel line by line.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **Constants.** The compiler works out constants that call a function, and proofs see only the value that comes out.
  The constants of this library are written as four digits. A constant of yours with `const_eval = True` is such a case.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only if
every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There should be
none.
