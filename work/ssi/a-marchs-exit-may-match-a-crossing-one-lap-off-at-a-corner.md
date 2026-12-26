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

Both choose a candidate that the certificate then judges, so a refusal is
expected and not a wrong section. Read, not run.

## Next

Break the tie by the chart state. The closure pair of the march has the
same choice to make (`ssi-closure-pair-reads-both-charts-as-metres`).
