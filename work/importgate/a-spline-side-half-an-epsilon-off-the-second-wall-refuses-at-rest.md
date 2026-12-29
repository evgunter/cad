---
id: a-spline-side-half-an-epsilon-off-the-second-wall-refuses-at-rest
kind: issue
title: step-import: a printed spline edge that one wall holds, and that the second wall's side misses by half an epsilon in its middle, refuses at the at-rest gate
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by `importgate/turned-ring` (PR 11543), which drew 168 files on main
`8229b7f49bd` at ε 1e-9.

**The scene.** A ruled loft of three squares (half-sides 1.0, 1.3, 1.1)
with a spline seam, whose second wall's middle control point is moved by
0.5 ε. Import refuses: the at-rest gate says that "the kernel holds no
image of the edge there". Half an ε is inside the band, so the two walls
meet there as far as the file says. The same side moved whole by 0.5 ε
imports in three of four poses.

**No wrong body.** Where the edge is off the second wall by 1.5 ε or more,
every pose refuses. The 50 bodies that import state the gap in the second
wall's `PcurveCertificate::envelope`, and it is at most 0.5 ε. The edge's
own certificate reads `max_residual: 0.0`, since it speaks for the wall
that it is described on.

**Why the whole-side match asks one wall.** `iso_of_wall`
(`crates/step-import/src/build.rs`) takes the first wall whose side the
printed spline repeats bit for bit. `side_piece` asks both walls, and the
whole side could ask through the same function, which would refuse an edge
that is off earlier and in clearer words.

**Not tried:** the other ε, rational sides, and the line, circle and locus
arms of the whole-side match.
