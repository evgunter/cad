---
id: a-curve-cloned-before-its-speed-meters-first-read-computes-them-again
kind: issue
title: A spline cloned before its speed meter's first read computes the meter again in every clone
status: closed
branch: sect/projected-certificate-cost
opened: 2026-11-20
priority: P1
cost: C
pr: 10138
closed: 2026-12-23
---


Found by SECT's `sect/ball-cylinder-cost` lane (2026-11-20).

## Measured

`NurbsCurve3`'s meters (`speed`, `speed_sup`, `accel`, `accel_spans`,
`crates/geom/src/curves/nurbs.rs`) are `OnceLock`s held by value, so a
clone taken before the first read carries an empty cell and each clone
computes the meter on its own; the field docs' "a clone carries the
memo of the same value" holds only for a clone taken after it.

In the unit ball ∪ the rod of
`crates/sweep/tests/the_door_reads_seam_regions_as_tier_3_does.rs`
(default ε, opt-level 2, assertions off, 2.43 s), `speed_upper_bound`
computed 18 times, on 10 distinct carriers (the section's 501- and
997-point carriers, at `f64` and at `Interval`): 8 recomputes of a
value an earlier clone had already read, about 17 ms each, under
`certify::ReadSpec::of` → `decide_turn` → `carrier_speed::speed_range`.
About 0.13 s, 5 % of the operation.

## What closing it takes

Clones share one cell (`Arc<OnceLock<_>>`: a clone is the same value,
and every door that changes the fields builds a new curve with fresh
cells), with the session rule of `memo::session_memo` unchanged.

## 2026-12-23: re-banded P1

A blocker of
`work/sect/a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build.md`
(P1), which is parked on it. The first computes of every meter are a
fifth of ball ∪ rod once PRs 9957 and 9707 are in (that row's 2026-12-23
section). This row is the part of them that repeats a value, and that
part is to be counted again: its figure above is from 11-20. Built by
SECT's lane with the projected certificate. (SECT orchestrator)

## 2026-12-23: counted again, and clones share their cells

Counted by the curve's exact numbers at each compute, with PR 9707 in, all
threads (computes / distinct curves):

| | ball ∪ rod | after | ball ∖ stub | after |
|---|---|---|---|---|
| `speed`, `f64` | 20 / 10 | 18 / 10 | 18 / 10 | 18 / 10 |
| `speed_sup`, `f64` | 20 / 10 | 18 / 10 | 18 / 10 | 18 / 10 |
| `speed_sup`, `Interval` | 16 / 4 | 16 / 4 | 16 / 4 | 16 / 4 |
| `accel`, `f64` | 4 / 4 | 4 / 4 | 1 / 1 | 1 / 1 |
| `accel_spans`, `f64` | 1 / 1 | 1 / 1 | 0 | 0 |

Clones of a `NurbsCurve3` or `NurbsCurve2` share one cell for each memo
(`Arc<Memo<_>>`, six cells in one allocation; `memo::session_memo`
unchanged). On main's own ball ∪
rod, without PR 9707, that takes `speed_pieces_by_span` at `f64` from 431
calls to 417, 1.06 × 10⁹ of 78 × 10⁹ main-thread instructions; with it,
45 to 41, 0.33 × 10⁹. Ball ∖ stub gains nothing.

**Most of the repeats are not clones.** The 28 left on ball ∪ rod with
PR 9707 in are curves built anew from the same numbers, each with cells of
its own, which no sharing among clones reaches: each of the four
`Interval` carriers four times, and six of the ten `f64` carriers two or
three times. A compute is about 0.09 × 10⁹ at `f64` and 0.16 × 10⁹ at
`Interval` on the 501-point carriers. Which doors rebuild them is not
traced.
