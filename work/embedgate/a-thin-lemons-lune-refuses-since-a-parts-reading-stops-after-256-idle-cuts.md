---
id: a-thin-lemons-lune-refuses-since-a-parts-reading-stops-after-256-idle-cuts
kind: issue
title: A thin lemon's lune is certified in 77 s and refused since a part's reading stops at the band after 256 idle cuts
status: open
opened: 2026-12-23
priority: P1
---

## Finding

`the_football_revolves::a_thin_lemons_lune_and_half_take_no_row`
(`crates/sweep/tests/the_football_revolves.rs`) is red at the default ε on
the gate since it took main `a706d710cda`. Before that it was green there and
red at ε = 1e-6 alone.

The lune is the lemon of `(R, r) = (-0.99999, 1)` turned through 2 rad. Its
cap shares its whole boundary with the wall, so the pair is asked whether the
cap is wholly within the band of the wall
(`clearance::part_distance::a_point_clear_of`): it needs one point of the cap
clear of the wall. The search reads 4,096 cells and finds none
(`CellBudget::WitnessCells`, faces `2v1` and `3v1`).

**Cause: the stall stop** (`part_distance::STALL_CUTS`, PR 9669). Each point's
distance to the wall is read by `distance_to_face`, which now stops at the
band after 256 cuts in a row that lower no end (`Read::AtBand`), and the
search counts that as no answer, as it does an undecided reading. Measured on
the merge at `85793e605a`, f64, opt 1, beside other running tests:

| | outcome | time |
|---|---|---|
| as merged | refuses, 4,096 cells read | 165 s |
| the stall stop switched off, nothing else changed | builds | 77 s |

So some reading of a point here pays again after more than 256 idle cuts. The
constant was measured on topo's asks (its longest paying idle run is 105, over
the rests); this body was not among them.

Not measured: how long the paying idle run is here, which points need it, and
the half lemon, which the row reaches only after the lune.

It blocks the gate's landing at the default ε.

## What would close it

**What a fix has to keep: the stall stop.** It saves real time elsewhere
(PR 9669 measured the slit ring's row at 29.8 s without it and 18.5 s with
it), so switching it off, or raising the constant, is not the answer.

**The question is the search's.** `a_point_clear_of` looks for one point of
the face clear of the other. A stalled reading says nothing about whether the
point is clear, and today the search treats it as an undecided reading: it
halves the cell and goes on, and a cap whose every point stalls spends the
budget. Two ways to ask it:

- whether a stalled reading should count as an answer about the point at all,
  or the search should come back to it with the cuts it has left;
- whether the search should keep the best point seen so far and spend its
  cuts there, rather than on new points that stall alike.

## At ε = 1e-6 it is another refusal (2026-12-23)

There the profile door refuses the lemon `(-0.99999, 1)`, and the row reads
the lune of `(-9.9999, 10)` turned through 2. That one refuses at the
finish on the walk's 65,536 cell pairs, not on the search for a clear point.
Asked directly (f64, opt 1): the budget ends on a cap against the wall
(`1v1`, a plane, and `3v1`, the spindle), after 222 s and 65,530 splits, of
which 7,910 cell pairs certified. At 4,096 pairs it ends on the two caps
(`1v1`, `2v1`) after 43 s. It was red at 1e-6 before the stall stop too.
`work/embedgate/a-thin-lemon-at-bulge-0-002-spends-the-pair-budget-at-1e-6.md`
is a sibling: another thin lemon that spends the pair budget at 1e-6.

Not traced: whether the budget goes on the long side of a strip. The lemon
is 0.089 m from tip to tip and 1e-4 m in greatest radius.

## mesh reads the same refusal on another lemon (2026-12-23)

PR 10076's mesh job is red on the thin lemon at bulge 0.002
(`crates/mesh/tests/a_thin_lemons_poles_are_its_rows.rs`), which stops at
its finish on `CellBudget::WitnessCells`, faces `2v1` and `3v1`: this row's
search and its pair.
