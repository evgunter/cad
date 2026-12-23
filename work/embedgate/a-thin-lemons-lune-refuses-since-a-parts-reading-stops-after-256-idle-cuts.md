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

## A lofted blade stalls too, and PR 9959 clears two of the bodies (2026-12-23)

`mesh::all lift_probes::every_loop_of_a_door_built_curved_face_has_a_lift_that_closes`
is refused at the default ε on the merged gate: a lofted blade 2 wide and
0.01 thick, `BandGap` between two of its spline walls (`3v1`, `4v1`)
beside the edge they share, with the bracket at (0, 0.0093). With only the
stall stop switched off, the gate certifies the blade.

PR 9959's own diff on the merged gate `eb80d42a811` (f64, opt 1, beside
other running tests) certifies both bodies this row's cause was tried on:

| body | stop on | stop off | PR 9959, stop on |
|---|---|---|---|
| the blade, its one ask | refused, 2.3 s | certified, 1.9 to 2.7 s | certified, 0.7 s |
| the thin lemon of `mesh::all a_thin_lemons_poles_are_its_rows::a_thin_lemon_meshes_at_its_poles`, its slowest asks | refused | not run | certified, 42 to 46 s |

So the blade's own cost is small. Its test still takes 383 s with PR 9959
(435 s with the stop off) against 6 s on main, because it finishes many
bodies: 645 asks, 0.57 s each on average with PR 9959, the slowest 3.4 s. No one shape holds
the time; the most is 69 s, on 45 cones cut by planes. The lemon's test
takes 101 s, nearly all of it in four asks of a spindle between two
planes.

Not run with PR 9959: the lune and its half
(`the_football_revolves::a_thin_lemons_lune_and_half_take_no_row`) and
the three demo-tour coils.
