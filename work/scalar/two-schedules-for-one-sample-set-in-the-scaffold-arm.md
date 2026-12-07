---
id: two-schedules-for-one-sample-set-in-the-scaffold-arm
kind: issue
title: The scaffold arm samples one set by two schedules: the carrier's matches f64 fractions 0, ½ and 1, the source's forms every share
status: open
opened: 2026-12-06
priority: P2
cost: M
---

## What is there

The scaffold arm of `crates/geom-brep/src/certify.rs` compares a carrier
and a mapped source at one sample set, scheduled two ways:

- the carrier side, `schedule_param`, matches `schedule_fraction(i, samples)`'s
  `f64` value against `0.0`, `0.5` and `1.0` and returns `t0`,
  `geom::mid_param(t0, t1)` and `t1` there, `Real::station` elsewhere;
- the source side, `MappedCurve::at_station` through
  `geom_brep::SubRange::station` (`crates/geom-brep/src/mapped.rs`), forms
  every share from the two integers, with the ends assigned as `at(zero)`
  and `at(one)` since PR 8169.

One sample set, two homes, and the carrier's reads an `f64` value to decide
a structural fact (which sample is the end). PR 8169 lost four `Sym`
theorems on `r2_link` to the difference at the last sample until
`SubRange::station` assigned its ends; the midpoint is still special on
one side only.

## The question

One schedule for both sides (an index-keyed `0`, `n` and, if it is to stay,
`n/2`), read by both, rather than an `f64` match on one and integers on
the other.
