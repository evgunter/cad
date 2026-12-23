---
id: a-thin-lemons-lune-refuses-since-a-parts-reading-stops-after-256-idle-cuts
kind: issue
title: A thin lemon's lune is certified in 77 s and refused since a part's reading stops at the band after 256 idle cuts
status: open
opened: 2026-12-23
priority: P2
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

## What would close it

Either a stop that this reading does not meet while it still pays (the search
wants a point clear, so a stalled point is only a reason to try another), or a
reading that clears a thin lemon's cap point in fewer cuts. Raising the
constant alone moves the slit ring's cost, which it was set for.
