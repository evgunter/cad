---
id: a-slot-narrower-than-two-walls-refuses-as-a-thin-wall
kind: issue
title: a body with a slot no wider than two walls does not shell, its sides read as a thin wall
status: open
opened: 2026-12-29
priority: P1
cost: E
---

Found by `shell/keyed-shaft`. A shaft of radius 10 mm with a keyway 1.6 mm wide,
its seams well clear of it, refuses to shell by 1 mm: `ShellError::WallClearance`,
gap 0.0016, needed 0.002. The two faces that it names are the keyway's sides, and what
is between them is air. The inset moves them apart, to 3.6 mm.

`wall_clearance` (`crates/topo/src/shell.rs`) takes two planes with opposed normals
as facing each other, and reads the gap as
`plane_offset(a.origin, a.normal, b.origin).abs()`. The sign that `abs` drops says
which side the material is on: where `b` stands on the side that `a`'s outward normal
points to, the space between them is outside both walls, and both offsets go away from
it. The gate's doc says that it may refuse faces that do not really face each other,
and gives a staircase as the case. A narrow slot is a commoner one, and the user can
do nothing about it but widen the slot.

The same holds of two slots whose sides stand so to each other across a body: a
shaft of six splines 2 mm wide refuses on the sides of two opposite splines.

A fix reads the signed gap, less the drift that the gate already takes for a tilt,
and passes a pair that is certainly the air's way round. A pair that the band cannot
tell is read as now. The rows: this keyway and these splines, held to their volume
(`sweep::test_support::keyed_shaft`), and a wall thinner than twice the thickness,
which still refuses.
