---
id: a-loops-restated-view-states-its-ends-through-from-computed
kind: issue
title: A closed loop's restated view states its ends through from_computed, which claims a zero tangent at a dual
status: closed
opened: 2026-12-25
priority: P1
cost: M
parent: from-computed-claims-a-zero-tangent-at-a-dual
refs: [an-edges-parameter-ends-enter-a-carrier-piece-as-constants]
branch: scalar/a-views-ends-are-the-loops
closed: 2026-12-25
pr: 11080
---


One site of INLANE's row
[an-edges-parameter-ends-enter-a-carrier-piece-as-constants](../inlane/an-edges-parameter-ends-enter-a-carrier-piece-as-constants.md),
taken here on 2026-12-25 because it is one of the last three places where a
dual reaches `Real::from_computed`, and the parent row closes when they are
gone. INLANE's row keeps its other sites.

`PeriodicNurbs3::clamped_view` (`crates/geom/src/curves/periodic_nurbs.rs`)
cuts a closed loop to a span. Where the span lies outside the two-turn opening,
the piece is cut whole turns back and `restated`: each interior knot moves on by
those turns, and the two ends are stated at the `f64`s that the caller asked
for, through `from_computed`. The caller may have read them off an edge's end
that moves.

INLANE's row has the reading of 2026-12-24 and the largest of the answers (the
end and the cut both in `T`). It did not ask what the readers of a view take
from its ends. If none takes them as the edge's own, the end can be the cut's
knot plus the turns, or a place.

Unit: single review. The brief is
`briefs/a-views-ends-and-from-computed-off-the-dual.md` on `scalar/briefs`.

## What the readers take from a view's ends (2026-12-25, read on `da1eed6f35`)

Read from the code, with nothing built. **The end is the edge's own, and it
is stored**, so it is neither the cut's knot plus the turns nor a place.

Stored:

- `EdgeCurve`'s `reading` (`crates/geom-brep/src/certify.rs`) holds the view,
  from the mint (`ReadSpec::of`) and from `EdgeCurve::carried`, at a dual too.
- `topo`'s `replace_face` (the re-anchor) and `offset_axial` (an edge whose
  charts hold) clone `EdgeCurve::carrier`, the view, into a new
  `EdgeCurveSpec`, so the view becomes the edge's stored carrier.
- `replace_face`'s `carrier_foot` and `corner_of_root` answer a net's held end
  knot as the edge's parameter. A dual has no lane that reaches them.

Taken as the edge's end and not stored: `piece_nets`' `held_at`
(`crates/geom/src/cover/readings.rs`), `carrier_net::carrier_span`, and
`Curve3::foot` on a view.

**Why the end is the asked number.** Readers compare it on the value channel:
`pcurve_cache/projected.rs` refuses a span past the net's domain
(`NoSpeedBound::OutsideDomain`), and `Knots::value_at` and
`Knots::restructure` match a parameter to a knot by its bits. The cut plus its
turns is another number wherever the end has the finer spacing: at a period
of 1, for 88% of ends drawn from (-0.1, 0) in a script.

**The end and the cut in `T`, and what that meets.** At `Interval` the
caller's end less the turns is inexact at those same ends, so it is no point,
and `Knots::restructure` asserts that an entered knot is one. The other order
subtracts nothing from the end: each knot of the opening moves on by the turns
in `T`, and the cut is made there at the caller's end. At `f64` the end
control points of a view whole turns away can then move by rounding.

## Closed by PR 11080 (2026-12-25)

A view is cut at the ends it is asked for, held in the scalar
(`crates/geom/src/curves/nurbs/cut.rs`): the opening's knots move on by the
whole turns, and nothing is subtracted from an end. `restated` is gone, and
no view reaches `Real::from_computed`.

What a reader of a view still cannot have is on other rows: a loop at
`Interval` whose moved knots are boxes
([a-loops-second-turn-stands-on-knots-rounded-apart-from-its-first](../nurbs/a-loops-second-turn-stands-on-knots-rounded-apart-from-its-first.md)),
and a face move that stores the view and not the loop
([a-flat-cut-across-a-joint-of-two-rods-cannot-be-moved-outward](../shell/a-flat-cut-across-a-joint-of-two-rods-cannot-be-moved-outward.md)).
