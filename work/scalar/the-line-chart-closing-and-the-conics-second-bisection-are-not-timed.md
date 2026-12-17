---
id: the-line-chart-closing-and-the-conics-second-bisection-are-not-timed
kind: issue
title: The line x chart closing and the conic's second bisection are not timed
status: open
opened: 2026-12-04
priority: P2
---

Found by PR 8161's reviews.

Two costs PR 8161 added to hot paths, neither measured:

- `crates/geom-brep/src/curve_face/line_patch.rs:835` (`closed`): every found line × chart crossing is narrowed on from the depth the walk stopped at to the scalar's spread, about 70 more levels for each crossing of each ray (`CLOSE_DEPTH`, line 177), each level reading the parts of a cut by proved signs. `ways` (line 895) builds every cut's parts before the first is tried. `solid_contain` casts these rays in number.
- `crates/geom-brep/src/half_angle.rs` (near line 990): a root reported on another copy of the turn than the walk found it on is bisected a second time, 64 halvings of the residual. A root on the walk's own copy is not (the copy count reads zero and the first bisection stands bit for bit).

What it needs: a timing of `solid_contain` on a spline body and of a circle × quadric face reading, before and after (`git log` for PR 8161's merge), by whatever bench the perf slate uses; then `ways` made lazy and the closing's depth trimmed if the numbers ask for it. `line_patch::Measure::depth` records the closing's depth, so the level count is readable from `read_measured`.
