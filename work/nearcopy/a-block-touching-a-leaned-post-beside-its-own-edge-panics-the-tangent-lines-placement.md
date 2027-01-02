---
id: a-block-touching-a-leaned-post-beside-its-own-edge-panics-the-tangent-lines-placement
kind: issue
title: A block that touches a leaned post, its own side a hair off the ruling, panics where the tangent line is placed in the block's face
status: open
opened: 2027-01-02
priority: P1
cost: M
---

`topo::union` panics, on main at f563aab9b16 too, where debug assertions are on:

> a point held on its face's carrier (settled by another decision) reads Ok(Negative) against it

It is `line_runs::line_runs_through_faces`, which places a tangent line in both faces as a point settled on each
carrier. A curved face answers `OffCarrier` there and the line is refused by a named fault
(`contain::settled_off_its_wall`). A plane is not asked, and the check panics.

**The pose.** A post: the unit disc as two arcs, extruded along (0.7, -0.4, 2.0), so its walls are elliptic. A block
with one face on the post's tangent plane at the angle `a` of the sketch, outside the post, z from 0.5 to 1.6, one side
`s` to the side of the ruling and the other 0.9 away. Of 104 poses drawn five panic, all in the union: `a` = 0.3 at `s` =
1e-6 and 3e-5, and `a` = 4.0 at `s` = 1e-6, 5e-6 and 3e-5. The other three operations answer. Why the line stands off
the plane by more than the band was not looked into.

`census::one_carrier::stand_along` places points of the same line, and there one definitely off a carrier says nothing.

**Closes when** the five answer, or refuse by what they could not read, with a row.
