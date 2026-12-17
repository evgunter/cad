---
id: c2-refuses-a-row-reaching-a-cones-apex-for-its-representations-zero
kind: issue
title: C2 refuses a shared row that reaches a cone's apex, reading the representation's zero as the dihedral's
status: open
opened: 2026-12-17
priority: P3
cost: E
---


## What

C2 (`crates/geom-brep/README.md`) says a shared row that reaches its chart's singular point (a cone's apex) refuses. Both designers of the end-crease fork (2026-12-17) found that the dihedral along a ruling into the apex need not vanish: only the cone's implicit gradient does. The reader already holds a ruling's normal across the apex (`contact::along`). So the refusal takes the representation's zero for the dihedral's, the same mistake the spindle's pole made.

## Owed

Read such a row with the normal field (the cone's tangent plane along the ruling), and narrow C2's sentence to what is actually unreadable.
