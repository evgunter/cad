---
id: a-centre-typed-in-rounded-decimals-contradicts-its-arcs-ends
kind: issue
title: An arc typed by its centre and ends in rounded decimals is refused, nine in ten when turned
status: open
opened: 2026-12-27
priority: P2
cost: M
design: true
---


`arc_to(Center { c, winding, p })` refuses an arc whose centre is not as far from
one end as from the other, past the band (`Gate::PathArcCenterEquidistant`,
`crates/profile/src/path.rs`). The refusal is true: three points rounded to
0.01 mm disagree by microns, and three rounded to 0.001 mm by tenths of one.

**Counted** (2026-12-27, ONEROUND; main, ε = 1e-9): 20,000 rounded rectangles and
20,000 slots at each rounding, radii 0.5 mm to 100 mm, turned by a random angle,
every point rounded, each arc given by its centre and ends. Refused at this check:

| | 0.01 mm | 0.001 mm |
|---|---|---|
| rounded rectangle | 92% | 91% |
| slot | 89% | 88% |

Under 1% of them are undecided, and the rest are refused outright. Along the axes
none is refused here, since the rounded points agree. The same shapes by a bulge, by three
points or by the tangent arc have no such check.

**What it tells the user today:**

> the authored centre is not equidistant from the arc's endpoints (|tip - centre|
> = 0.0475981722 m, |end - centre| = 0.0475920088 m): the three authored points
> contradict each other. Nothing is re-projected — an authored point is never moved
> to make a construction work; fix whichever of the three is wrong

And where the difference is in the band:

> whether an authored centre is as far from one end of its arc as from the other is
> undecided: margin -8.620683248847238e-9 lies inside the ambiguity band (1e-9,
> 1e-8). Recourse: move the geometry, or, if this size is intended, tighten the
> tolerance below 8.62e-10 m

Neither says that the arc can be given another way, and at these numbers none of
the three points is wrong by more than it was rounded.

**The question**: what should this form ask for, or do, where the three points
disagree by a little? `docs/PATHS-DESIGN.md` §2a ("`Center { c, winding, p }`") has the rule
as it stands: "Whether
both ends are equally far from `c` is checked and never repaired", since moving any
of the three would move a written point.
