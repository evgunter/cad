---
id: lift-compare-reads-a-nan-replay-value-as-equal
kind: issue
title: profile lift: compare reads a NaN replayed value as equal, so the lift's own check of its program passes on it
status: open
opened: 2026-12-25
priority: P3
cost: E
---


## Finding

`compare` (`crates/profile/src/lift.rs:748`) is the check that decides
whether a lifted program replays to its source, and so whether the lift
answers `LiftOutcome::Lifted` or `LiftOutcome::Mismatch` (`:302`). Its value
test is, at `:825`:

```rust
if ulps(x, y) > VALUE_EQUAL_ULPS && (x - y).abs() > VALUE_EQUAL_ABS {
    verdict.equal = false;
}
```

Where one of `x`, `y` is NaN, `ulps` answers `u64::MAX` by its non-finite
arm (`:864`), which is the refusal. But `(x - y).abs()` is NaN, and
`NaN > 1e-12` is false, so the conjunction is false and `equal` stays true.
The pair is reported `Lifted { fidelity: ValueEqual, worst_ulps: u64::MAX }`.

`worst_abs` hides it as well: `if abs > verdict.worst_abs` (`:820`) is false
for a NaN `abs`, so the reported worst gap is that of the other values.

An infinite value on one side alone is caught, since its difference is
infinite.

## What it takes to reach

A NaN on one side only, or two NaNs of different bits (the same bits are 0
ulps). The source's own fields are gated finite before the lift
(`:348-358`), so it is the replayed table's fields, or `ellipse_values`
(`:849`) computed over either, that would have to carry it. No input that
does so was found: this is the guard failing open, not a wrong lift seen.

## What closing it takes

Ask the test the other way, so that a comparison with NaN is a mismatch:
equal where `ulps(x, y) <= VALUE_EQUAL_ULPS || (x - y).abs() <=
VALUE_EQUAL_ABS`. Fold `worst_abs` with a maximum that keeps NaN, or read a
NaN gap as infinite, which is what `Verdict::incomparable` reports. A row
with one replayed value set to NaN goes red on the present code; the
`compared` helper the tests at `:989` and `:1025` use already takes an
altered replay.

## Not verified

Read, not run.
