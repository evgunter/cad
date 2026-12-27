---
id: a-wall-with-a-wide-slot-in-its-side-is-refused-as-inside-out
kind: issue
title: step-import: a cylinder or cone wall whose only two circle arcs are the sides of a slot open to its edge is refused as inside out, though it is not
status: closed
opened: 2026-12-25
priority: P3
cost: E
closed: 2026-12-27
pr: 11932
---


Found by inspection in a code-quality scan; not run.

## What

`wall_inversion` (`crates/step-import/src/normalize.rs`) reads which way
a cylinder's or a cone's face is wound off the circles in its outer loop.
Where there are exactly two, at two levels, walked in opposite
directions, it takes them for the wall's lower and upper rims, says the
face is wound counter-clockwise where the lower one runs in `+u`, and
refuses the file where that disagrees with `same_sense`.

Two such arcs need not be rims. Where they are the two sides of a slot cut
into the wall, the material is below the lower one and above the upper
one, so each runs the other way and the reading is the exact opposite.
The gate's comment calls opposite directions at distinct levels "every
coherent wall rectangle's property", which holds, but the converse is what
the code uses.

## The input that shows it

A cylinder wall over `u` in `[0, 5]` rad, its bottom and top cut by
oblique planes (ellipses, near `v = 0` and `v = 10`), with a slot over `u`
in `[0, 2.5]` and `v` in `[4, 6]`, open at the side `u = 0`. With
`same_sense` `.T.` its outer loop, walked with the face on the left, is:
the bottom in `+u`, up the side at `u = 5`, the top in `−u`, down the side
at `u = 0` to `v = 6`, along `v = 6` in `+u`, down to `v = 4`, along
`v = 4` in `−u`, and down.

The two circles are at `v = 4`, in `−u`, and at `v = 6`, in `+u`. The
lower runs in `−u`, so `ccw` is false, `face.sense` is true, and a valid
solid refuses with "an ORIENTATION-INVERTED cylinder/cone wall face".

Both arcs have to turn more than 2 rad: `chart_direction` reads no
direction from less, and one unread rim leaves the face to the kernel. A
flat end also saves it, being a third circle. So the shape is uncommon.

## What would close it

The rim pair licenses the reading only where nothing else in the outer
loop can lie outside them: every other use is a generator of the wall (or
its seam) running between the two levels. Any other loop is left to the
kernel's sense gate, as the doc says anything unlike a rectangle is. The
refusal is also only an earlier wording of the kernel's own
(`CurvedSenseInverted`), so removing the pass for this shape loses no
check. A row with the wall above, in both senses.

## Closed

`wall_inversion` reads the rim pair only where every other edge of the outer
loop is a line, which on a cylinder or a cone is a generator. Generators keep
their azimuth, so two arcs beside them alone bound a chart rectangle, and no
level of a generator's end has to be read. Any other wall goes to the at-rest
gate, which reads its side by its area. Run before the change, the wall of
this row refused as described. Pinned by
`a_wall_slotted_from_its_side_reads_back`
(`crates/step-import/tests/a_wall_slotted_from_its_side_reads_back.rs`): six
walls, on a rod, a ring and a frustum, and each with the wall stated inside
out, which the gate refuses.
