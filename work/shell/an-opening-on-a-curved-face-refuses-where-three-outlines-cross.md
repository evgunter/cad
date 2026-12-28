---
id: an-opening-on-a-curved-face-refuses-where-three-outlines-cross
kind: issue
title: An opening on a curved face refuses where three outlines of its rim run into each other
status: open
opened: 2026-12-26
priority: P3
---

The rim of an opening is cut from two regions of one surface, the opened face
and the hollow behind it: each outline of the one is cut where it crosses an
outline of the other, and the loops that come of it are sorted into faces
(`crates/topo/src/shell/outline.rs`, `pieces`). Whether a loop is a face's
outer boundary or its hole is read off its turn, and that is read on a plane
alone. On a curved face it is known without that where two outlines cross and
no third does, and else the opening refuses: "which outlines bound one piece of
the rim could not be read. There is no way through yet".

*Seen at.* Half a stepped shaft (the outline (0,0) (20,0) (20,10) (10,10)
(10,40) (0,40), turned half way), opened at its narrow round wall, with a slot
of 6 by 8 mm cut into that wall near the step. Where the slot stands nearer to
the step than the wall is thick, its wall and the step's run into each other,
and the opened face's outer boundary, the hollow's, and the hollow's round the
slot make one group. A slot 0.5 mm off refuses at 1 and 2 mm, one 1.5 mm off at
2 mm, and one farther off opens. A flat face with the same three outlines opens.
The row is `half_a_stepped_shaft_opens_beside_a_slot_by_its_step`
(`crates/sweep/tests/shell_openings_beside_risen_walls.rs`).

*A way.* A loop's turn on a chart that unrolls: the outlines of an opening that
does not wrap lie in one stretch of the chart, so a cylinder's and a cone's
loops can be wound there as a plane's are.
