---
id: binds-nominal-compares-the-whole-variable-table-for-every-profile
kind: issue
title: every evaluation compares the document's whole variable table three times for every profile, evaluated or not
status: open
opened: 2026-12-24
priority: P2
cost: E
refs: [a-chain-of-cuts-re-checks-the-whole-body-at-every-cut]
---

Counted in instructions (callgrind, one thread, assertions off) through
the document door at `b33baf073e`: one more `Subtract` on a chain of cuts
that is already evaluated and handed in as the prior.

| cuts before it | 24 | 99 | exponent |
|---|---:|---:|---:|
| the evaluation | 549M | 2,177M | 0.97 |
| `binds_nominal` | 3.1M | 47.6M | 1.92 |

## The finding

`binds_nominal` (`crates/editor-core/src/eval/mod.rs`) says whether the
variables an evaluation binds are the nominal ones, by comparing the two
whole tables. `ProfileLane` at `f64` asks it in `is_first_pass`,
`pass_one` and `nominal_results`, 15.9M each at 99, so three times for one
profile. The prior holds every profile here, and the cost is there all
the same, so it is asked for profiles that are not evaluated again. Every
hole adds a profile and variables, so the product grows with the square.

Read from the code and the counts, not traced: how many times one
evaluation asks.

## An answer

The two tables are one evaluation's, so the question has one answer for
the whole of it: ask it once and hand the answer down.
