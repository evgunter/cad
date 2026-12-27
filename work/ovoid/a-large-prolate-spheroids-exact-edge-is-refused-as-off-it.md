---
id: a-large-prolate-spheroids-exact-edge-is-refused-as-off-it
kind: issue
title: A prolate spheroid a kilometre across refuses an exact edge, and leaves edges a dozen epsilon apart undecided
status: open
opened: 2026-12-27
priority: P2
cost: M
---


Two reads of a spheroid face's edges are wider than the band where the
spheroid is kilometres long. Both refuse, and neither gives a wrong number.

- **An exact section refused as off its surface.** `Stretch::distance`
  (`crates/geom-brep/src/props/curved/spheroid/aslant.rs`) reads an edge's
  farthest stand from its spheroid at the size of the spheroid, so at radii
  1000 by 100,000 m the rounding of the points alone is past ε = 1e-9: 4 of
  150 exact sections refuse as `RimRead::Fit`.
- **Two edges 12 to 200 ε apart left undecided.** `edges_apart`
  (`crates/geom-brep/src/props/curved/spheroid/apart.rs`) reads the distance
  between them some 1e-8 wide where `a·κ` is 2000 m or more, so 31 of 700
  tangent pairs are `Escalated`. More pieces do not help: 65,536 refuse the
  same 31.

Both counts are of PR 11774's reviews, whose probes are on
`ovoid/review-measure-fixes-k6` (`review/tangent.py`).

**True when done.** Each is read about a point near the edges and not about
the spheroid's centre, or the band that they are asked at is one that these
sizes can be read to.
