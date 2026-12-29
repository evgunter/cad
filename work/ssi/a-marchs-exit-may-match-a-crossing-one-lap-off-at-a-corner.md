---
id: a-marchs-exit-may-match-a-crossing-one-lap-off-at-a-corner
kind: issue
title: A march's exit takes the nearest crossing in space, which cannot tell two chart copies of one point on one side
status: open
opened: 2026-12-26
priority: P4
cost: E
---

`Ends::match_exit` (`crates/geom-brep/src/ssi/ends.rs`) takes, of the
unused crossings on the side that the step left through, the one nearest
in space. The side is read in the chart, so the two copies of a seam are
told apart. Two crossings on **one** side at one point of space are not:

- at the corner of a wall closed both ways, or where the crossing on one
  wall's side also lies on the other wall's seam;
- on a collapsed side, whose every crossing is one point.

There the distances tie and the lower index wins. `close_at` then ends the
march at that state, which can be a lap from the last sample in the chart.
Its own test, in space too, sees no jump.

**The curve is certified, and the end that it is labelled with is not.**
`Ends::finish` makes the wall images afresh from the carrier, and nothing
checks `BranchEnd::Rim { to }` against the image's end. So where two
branches end at one point of space, at two places on one side, they can
swap those places and both come back `Ok`. Where only one ends there, a
crossing is left over and a refusal is expected. Found by the review of
PR 11476. Read, not run.

The case to run is a side that crosses itself: the nodal cubic
`(t² − 1, t³ − t)`, `t ∈ [−1.5, 1.03]`, extruded over `z ∈ [0, 1]`, cut by
the plane `z = 1 − 8y − 2.4x`.

P4 while the section value's readers take only the end's side, on which
both places agree. The first reader of the end's `t` raises it.

## Next

Break the tie by the chart state. The closure pair of the march has the
same choice to make (`ssi-closure-pair-reads-both-charts-as-metres`).
