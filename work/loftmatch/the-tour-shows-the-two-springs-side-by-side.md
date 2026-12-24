---
id: the-tour-shows-the-two-springs-side-by-side
kind: issue
title: The tour shows a swept spring and a screwed one side by side
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Give the project box's spring its own montage cell that shows two springs
at one size:

- what a sweep along the helix makes (`demos/tour/src/projectbox.rs`
  `spring`, `sweep_body`): the wire turns about no tangent, so it rolls
  against the axis;
- what a screw makes (`Node.screw_sweep` with `ScrewStance.beside`, or
  `sweep::screw_sweep`): the wire keeps a face to the axis.

The section is wide enough there for the difference to be seen, which it
is not inside the box. The project box then stops carrying the spring's
walls (its Pappus volume, its lowest corner on the boss top, the section
passing over it), which move to the new cell, and `demos/README.md`'s line
for it changes with them.

This is what was left of
`a-square-wire-spring-whose-wire-keeps-a-face-to-its-axis-cannot-be-written`,
which holds the first statement of the cell and the measurements.
