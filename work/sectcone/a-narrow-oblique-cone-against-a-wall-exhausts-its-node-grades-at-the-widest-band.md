---
id: a-narrow-oblique-cone-against-a-wall-exhausts-its-node-grades-at-the-widest-band
kind: issue
title: A narrow cone on an oblique axis against a wall through its apex exhausts the node grades at ε 1e-6
status: closed
opened: 2026-12-17
priority: P3
cost: M
closed: 2026-12-26
pr: 11224
---



Disclosed by the second fix pass of PR 9527 (`sectcone/r3-node-exit`),
which restored the ℝ³ lane's grade climb at an apex node
(`ssi.rs` `finish_r3`, `grades_on_r3`, up to `ends::NODE_GRADE_LEVELS`)
and typed its end (`SsiError::NodeGradesExhausted`).

At ε 1e-6, a cone of half-angle 0.3 or less on an oblique axis against
a wall through its apex refuses the carry with
`NodeGradesExhausted { levels: 5, refusal: TubeProbeSilent { rungs: 18, refused: 18 } }`:
every rung's enclosure is refused at every level. Read at half-angles
0.15, 0.2 and 0.3 about `(1, 1, 1)` and `(1, 2, 2)`, and 0.3 about
`(0.3, −0.8, 0.52)`, against the wall of radius 0.5 centred 0.5 off the
apex on the axis's first orthonormal side, along its third. The same
cones against the ball through the apex carry (up to three levels on),
as do walls at half-angle 0.4 and up, a turned wall of radius 0.7, and
every pose about `(2, 1, 2)` and `(3, −1, 2)`. At ε 1e-9 every pose of
those sets carries, and at 1e-12 every narrow pose (half-angles 0.15
to 0.6 about `(1, 1, 1)`, `(1, 2, 2)` and `z`, ball and wall), up to
four levels on.

What the refusal reads: on every rung the first refused link is link 0
of the chain, the first box beside the apex's cube, about `1.1–2.0e-2`
wide and centred `1.9–2.5e-2` from the apex, padded `2–5e-4`, against
cubes of `2e-2` across half. That box is about as wide as its distance
from the apex, and the cone's gradient enclosure over it is refused. At
the widest band the march's coarse chord into the cube (its last
samples, settled toward the apex) sets that box's width, not the
grade: grading the carrier finer leaves the box beside the cube as
wide.

Pinned by `crates/geom-brep/tests/cone_pair_section.rs`
`a_narrow_oblique_cone_against_a_wall_exhausts_its_grades_at_the_widest_band`
(the half-angle 0.2 cone about `(1, 1, 1)`: refused typed at ε 1e-6,
carried at 1e-9 and 1e-12).

The work: a first box beside the cube narrow enough for the cone's
enclosure, at the widest band. Candidates, none measured: settling the
march's samples into the cube densely enough that the box beside the
cube is a share of its distance from the apex; or splitting that box
toward the apex before the tube is read, as the boxes beside it already
narrow in proportion to their distance (`NodeCubes::pad`).

## Closed by PR 11224

A fitted carrier's spans are the fit's own there, and not one a sample
of the march, so the box beside the cube is no longer the march's last
chord. At ε 1e-6 the wall poses at half-angles 0.1, 0.15, 0.2 and 0.3
about `(1, 1, 1)`, `(1, 2, 2)` and `(0.3, −0.8, 0.52)` each carry two
arcs, checked as the row checks them: on both surfaces within ε, each
ending at the apex at both ends. At 0.05 and 0.02 the march refuses
earlier, on its seed (`SeedInNode`), as main does on the march's own
cube. The row is now
`a_narrow_oblique_cone_against_a_wall_is_carried_at_every_band`. No pose
known exhausts the climb, so no row raises
`SsiError::NodeGradesExhausted` from a section.
