---
id: a-loops-restated-view-states-its-ends-through-from-computed
kind: issue
title: A closed loop's restated view states its ends through from_computed, which claims a zero tangent at a dual
status: open
opened: 2026-12-25
priority: P1
cost: M
parent: from-computed-claims-a-zero-tangent-at-a-dual
refs: [an-edges-parameter-ends-enter-a-carrier-piece-as-constants]
branch: scalar/a-views-ends-are-the-loops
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
