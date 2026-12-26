---
id: a-closed-collapsed-side-has-no-turn-or-side-reading
kind: issue
title: a spline net's collapsed side along a channel the net closes (a NURBS cone's apex) has no turn or side reading, so a half turn refuses Discontinuity and a gap the marks leave undecided refuses ClosedSide
status: open
opened: 2026-11-22
priority: P1
cost: H
refs: [a-nurbs-wall-with-a-collapsed-boundary-column-has-no-loop-joint]
---


Filed by CHARTTAIL's `charttail/collapsed-column` lane, from its
review's finding (PR 7325).

A spline net's collapsed side is a chart singularity (DESIGN
`[extensibility]`). Where the side runs along a channel the net closes,
as a NURBS cone's apex row does along its closed `u`, a joint at the
point is a turn about it, as at an analytic cone's apex. On a spline
chart no reading states that turn, or the face's side of the point.

`crates/topo/src/pcurves/decision.rs` `decide_joint` keeps the chart-gap
decision of the marks there, as main does. Across the seam, the
`spline_cone()` apex joint (1, 0) → (0, 0) reads a period over. Half a
turn, (0.75, 0) → (0.25, 0), reads `Discontinuity`: a decided refusal of
a face corner that may be legal, since the point is a turn, not a cut.
A gap within the band of a period, (1, 0) → (1e-9, 0), which the marks
leave undecided, refuses `SingularMiss::ClosedSide`. Pinned by
`pcurves/collapsed_side_rows.rs`
`a_collapsed_side_along_a_closed_channel_keeps_what_its_gap_decides`.

## Fix

Give a spline net's closed collapsed side the turn an analytic pole has
(`singular_turn`): the angle about the point between the two edges,
read on the face's side. That needs a direction about the point on a
spline chart, which the analytic charts read off their axis.

**Likely met on an egg in one closed wall (SPLINEWALL, 2026-12-26).** Measured on `splinewall/ovoid-probe` (`8ad512f803`, not for merge), release, ε 1e-9, bodies about 1 m tall:
an egg whose side is one wall, C¹ across its seam, refuses at rest in memory
and by STEP: `CurvedSideUnread`, `NotFound`, from `spline_trim::chart_side`.

**P1 (2026-12-26):** a revolved spline mints one closed wall
(`the-revolve-mints-the-exact-nurbs-wall-where-no-kind-fits`), so a full egg waits on
this row.

## Read 2026-12-26 (nothing run)

Does the egg above meet this row? Its `NotFound` is neither of the refusals
that this row names, so it was traced:

- `NotFound` is raised at the end of `side_within`
  (`crates/topo/src/spline_trim/side.rs`), when no point that the loops wind
  round once stands clear of every edge. `face_side` calls it after
  `Lift::read`, the chain and the rows have all been read. So no joint
  refused: a joint that did would have come out as `Unlifted`.
- `decide_joint` (`pcurves/decision.rs`) on a side along a closed channel
  returns `by(ordinary)`, the turn the marks' gap gives, wherever that
  decides. Likely, then, a joint at a pole of the egg was given a turn from
  the gap alone, and the loop so lifted bounds no region. That would be this
  row's missing turn, met as a wrong lift and not as a refusal. Not shown.
- `chart_side`'s spline arm passes `both = false` to `face_side`, so
  `one_outline` is never asked of a net whose loops pass two collapsed ends,
  though `singular_points` (`geom-brep/src/chart_singularity.rs`) does list a
  net's collapsed sides and `passes_both_poles` reads that list. With
  `both` true a face of one loop refuses `BothPoles`, so turning it on
  alone would change the egg's refusal and not remove it.

Next step: print the egg's loop deck at each pole joint and `NotFound`'s
measured depth (`deepest`). A depth of zero says that nothing was wound.
