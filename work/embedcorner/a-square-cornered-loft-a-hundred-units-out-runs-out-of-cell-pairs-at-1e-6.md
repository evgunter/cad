---
id: a-square-cornered-loft-a-hundred-units-out-runs-out-of-cell-pairs-at-1e-6
kind: issue
title: At ε 1e-6 a square-cornered loft a hundred units out, and bitten at a corner, runs out of its 65536 cell pairs, red since PR 11539 added the row
status: open
opened: 2026-12-30
priority: P2
cost: M
---

Found by GREEN (lane A, round 18) from the 12-29 nightly, which ran it at three ε.

## What

`crates/sweep/tests/a_square_cornered_loft_is_read_at_its_corners.rs`,
`a_square_cornered_loft_cut_and_set_in_a_plate_is_embedded_in_every_pose`, fails at
ε 1e-6 and passes at the default and the least. At 1e-6, 32 of its questions answer
`Refused(Budget { stop: Pairs { max_cell_pairs: 65536 }, .. })` where the row wants
`Embedded`, or a refusal across one of the bite's edges:

- every body "a hundred units out" (the plate less and with the loft, the loft below and
  above a level and a leaning cut, and the bitten loft whole and pair by pair);
- the bitten loft in its other four poses (as built, mirrored, on non-dyadic coordinates
  and turned), pair by pair across `EdgeKey`s 17, 23, 24 and 26, and as built whole.

None reads `Crosses`, so none is a wrong answer: the question stops at the row's own
budget (`BUDGET`, 65536 pairs).

## Since when

**Red since the row came in, with EMBEDCORNER's PR 11539** (`embedcorner/spline-corner`,
merge `8460d1c22c6`). At that merge it fails at 1e-6 with the same 32 refusals, but for
one face key in the bitten loft's whole question a hundred units out. Its CI ran it at the
default ε only. Main `ead2af0cdc1` reads the same.

It is pinned at 1e-6 (`test_utils::pinned_red::row`), citing this row.

## Done when

The row passes at 1e-6 under its budget, or the budget it asks is changed with the
reason, and the pin comes off.

## It also runs past the nightly's half hour at 1e-6 (2027-01-02, GREEN lane A)

The nightly ends a test at 1800 s. At 1e-6 this row took 1774 s to fail in the 12-29
nightly, and it timed out in the 12-31 and Jan 2 nightlies (1800 s), so its pin is never
reached there. At the default ε and the least it passes in 70 to 150 s. Where the time goes was
not read; the 32 questions that spend the whole budget of 65536 cell pairs before they
refuse are a likely place. Held here as a timeout beside the refusals.

