---
id: an-opening-on-a-curved-face-refuses-where-its-rims-outlines-cross
kind: issue
title: An opening on a curved face refuses where a hole's outline crosses an outer boundary
status: open
opened: 2026-12-26
priority: P3
---

The rim of an opening is cut from two regions of one surface, the opened face
and the hollow behind it: each outline of the one is cut where it crosses an
outline of the other, and the loops that come of it are sorted into faces
(`crates/topo/src/shell/outline.rs`, `pieces`). Whether a loop is a face's
outer boundary or its hole is read off its turn, and that is read on a plane
alone. On a curved face it is known without that in one case: two outer
boundaries, or two holes, cross, and no third outline does. Else the opening
refuses: "which outlines bound one piece of the rim could not be read. There is
no way through yet". So two outlines are enough, where one is a hole's and the
other an outer boundary, and so are any three.

*Seen at two.* Half a tube of radii 4 and 30, 40 long, with a pocket milled into
its round side down to radius 14, from y = 10 to 30, opened at the pocket's
round floor at 1 mm. With a slot through that floor 1.5 mm from the pocket's
wall it opens. With the slot 0.5 mm from the wall it refuses. The hollow's outer
boundary is outside the floor all the way round, so what crosses is the floor's
own edge and the hollow's outline of the slot. The same on a flat floor opens.
The row is `a_round_floored_pocket_opens_beside_a_slot_by_its_wall`, on a cube
with such a pocket.

*Seen at three.* Half a stepped shaft (the outline (0,0) (20,0) (20,10) (10,10)
(10,40) (0,40), turned half way), opened at its narrow round wall, with a slot
of 6 by 8 mm cut into that wall near the step. Where the slot stands nearer to
the step than the wall is thick, its wall and the step's run into each other,
and the opened face's outer boundary, the hollow's, and the hollow's round the
slot make one group. A slot 0.5 mm off refuses at 1 and 2 mm, one 1.5 mm off at
2 mm, and one farther off opens. A flat face with the same three outlines opens.
The row is `half_a_stepped_shaft_opens_beside_a_slot_by_its_step`. Both rows are
in `crates/sweep/tests/shell_openings_beside_risen_walls.rs`.

*A way.* A loop's turn on a chart that unrolls: the outlines of an opening that
does not wrap lie in one stretch of the chart, so a cylinder's and a cone's
loops can be wound there as a plane's are.
