---
id: outside-the-ring-spells-the-polygon-orientation-rule-by-hand
kind: issue
title: step-import: outside_the_ring compares a ring's signed area with the face's sense by hand, where PolygonOrientation has the rule
status: open
opened: 2026-12-27
priority: P4
cost: E
---

Found by the sweep that closed
[`step-import-spells-the-polygon-orientation-rule-by-hand`](step-import-spells-the-polygon-orientation-rule-by-hand.md),
by inspection.

`outside_the_ring` (`crates/step-import/src/chart.rs:625`) asks whether a
torus face's one ring turns as a hole does with
`if sense { area < 0.0 } else { area > 0.0 }`. The rule, that the polygon a
face's boundary draws in its chart is counter-clockwise exactly when its sense
is set, has a home: `geom_brep::PolygonOrientation`. The answer is right; only
the spelling is a copy.

It was left because PR 11743 (`importgate/holes-in-spline-walls`) rewrites the
same expression.

## What would close it

Once that PR is in, pass `FaceSpec::drawn()` in place of `sense` and ask it.
