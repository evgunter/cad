---
id: two-revalue-documents-part-at-a-period-mark-read-at-exactly-zero-on-the-gate
kind: issue
title: On the gate, two documents built at two parameter values take different decisions after a period mark reads exactly 0 in one and a rounding below in the other
status: open
opened: 2026-12-23
priority: P1
---

## Finding

Found by the landing census on `embedgate/gate` `300744510a`, default ε,
f64. Both tests pass at the default ε on main's nightlies of 20 and 21
December:

- `editor-core::all revalue_corpus::revalue_boss_union`
- `editor-core::all revalue_corpus::revalue_plate_param`

Each builds its document at `p0` and at `p1`, all variables moved, and
compares the decisions taken. On main each compares in step, the move in
which every variable grows by the same share. On the gate neither move
keeps the two builds together: "the builds at p0 and p1 took different
decisions under both moves" (`crates/editor-core/tests/revalue_corpus.rs:196`).

**What parts them, under the apart move** (read off the two
`…_apart_to_its_parting` tests, which stop there and print it):

| document | decision | predicate | margin at `p0` | margin at `p1` | next decision at `p0` | in step on main |
|---|---:|---|---:|---:|---|---:|
| `boss_union` | 2169 of 24,708 | `period_near_mark` | −8.881784197001252e-16 | 0 | `period_near_mark` | 2,626 |
| `plate_param` | 5196 of 22,411 | `period_near_mark` | 0 | −8.881784197001252e-16 | `curve_carrier_gap` | 3,345 |

The mark is `crates/geom-core/src/period.rs:538`. One side is exactly 0
and the other one rounding below it, so the two answers have different
signs and the builds take different paths after it. The in-step move
parts too, but the test does not say where.

`work/onecopy/main-red-revalue-boss-union-answers-two-period-near-mark-decisions-on-either-side-since-6482.md`
is the same predicate read at 0 against a rounding, on main, at
ε 1e-6 and 1e-12. There the builds flip and stay in step; here they
part, at the default ε.

## Not known

**Whether a decision of the finished body changes, or only the gate's own
reading of it.** If the parting falls inside the at-rest question's walk,
the walk reads other cells and the body is the same: P2. If it falls in
the build, the two bodies were made on different branches: P1. It is
P1 until that is read. To settle it, print the stack at that decision (the
index above, `p0` and `p1`) and see whether `clearance::embedded_at_rest`
is on it.

## Owed

Neither test is re-pinned until then. A count or a new parting place
would pin a decision that turns on the last bit.
