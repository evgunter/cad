---
id: arc-distance-floor-picks-its-follow-up-reading-by-kind
kind: issue
title: arc_distance_floor picks its row name by the carrier's kind, and its piece walk by geom-brep's kind match for an exact cover, where the cover could say whether its nearest distance is exact
status: open
priority: P3
cost: M
opened: 2026-11-14
---


`topo` `splitting::containment::arc_distance_floor` reads every
carrier's floor from its cover's nearest distance (since
`cover-kind-match-gate`), but still matches on `Curve3` to choose two
things: the `ArcFloor` variant, which names the decision row the cell
door reads it on (`cell_region`'s `SEGMENT`/`CONIC`/`BALL`), and whether
a piece walk (`ArcPieces`) follows a floor that is not clear (a spiric
and a spline only). Both follow from one fact about the cover, whether
its nearest distance is the arc's own (a segment's, a circle arc's) or a
bound on it, which the cover has no reading of. `geom_brep::extent`'s
`cover_is_exact` answers the same question by its own kind match. A
`Cover` reading of it would retire both matches; the row names are
recorded verdict names, so merging or renaming them is its own move.
`scripts/gates/cover-kind-match.sh` pins the match (`arm`,
`splitting/containment.rs`). (boxes-cover7 lane)

**The walk's half moved (2026-12-03, PR 8075, `embedcorner/past-corner`).**
The piece walk now follows every cover whose nearest distance is not
the arc's own, read from `geom_brep::extent::cover_is_exact` (made
`pub` for it): an ellipse, a spiric and a spline, not a line or a
circle. That is the one home of the split this row names, so the floor
no longer spells its own; it is still a kind match, in geom-brep. The
row-name half stays a match in `arc_distance_floor`
(`FloorReading`, read once through `ArcFloor::clears_as`).
