---
id: a-cylinder-rims-lever-is-computed-three-times
kind: issue
title: A cylinder rim's lever is computed three times on one edge, a fifth of validate
status: open
opened: 2026-12-22
priority: P2
cost: C
---


## The finding

`cylinder_boundary` (`crates/geom-brep/src/props/curved.rs`) reads
`ExtentBall::of_covered(e.carrier.cover()).lever()` three times on each rim,
for the axis class, the tilt and the incidence. Each reading covers the arc
afresh, about 318,000 instructions, and the three are 37% of `validate` at
`3cee88e` (22% at `206ab86`). The file's other circle readers do the same twice.

## What a fix is

Read it once per rim and pass the number. The value, the margins and the
order of the decisions stay as they are.

Measured with `tools/scn/count.sh` on the branch `analysis/speed/daily`.
