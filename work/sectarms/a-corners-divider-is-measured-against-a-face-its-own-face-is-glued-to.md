---
id: a-corners-divider-is-measured-against-a-face-its-own-face-is-glued-to
kind: issue
title: A corner's divider is measured against a partner's face that its own face is glued to, though the glue says that it lies there
status: open
opened: 2026-12-29
priority: P2
cost: E
---

Found by the `sectarms/germs-order-along-a-spline-edge` lane, as stop 17 of
`work/sectarms/a-loft-cut-in-two-does-not-unite-again.md`. **No body needs it
that anyone has met.**

## What

A reflex or half-turn sector is divided by a ray that lies in its own face.
Where that face is glued one carrier with a face of the partner's, the ray lies
on the partner's face too, by the glue's record. An edge that bounds the sector
is read so (`recorded_on`). The divider is not: `side_read`
(`crates/topo/src/boolean/sectors.rs`) measures it.

## The sector that shows it, made by hand

A sector whose divider leaves the partner's wall at an angle, both faces glued
as one:

| The divider stands off the wall by | Read | By the record |
| --- | --- | --- |
| a few times the band's upper bound over its arm | refuses, in band | on the wall |
| 0.1 | a side, `Out` | on the wall |

The second is a wrong answer about a divider that no reading of a body makes:
a divider drawn in the face cannot stand so far off it.

## What bodies do

On main `0a429e6f53a`, at 1e-6, 1e-9 and 1.37e-12, the same with the cure and
without it: 54 unions of cut lofts, 38 of notched lofts, and 70 operations on
a ball and a rod. Of the dividers that the record would answer for, 440 reads
at each ε were followed. All read on the partner's face, and the farthest
stood 0.0016 of the band's zero off it.

## The cure

At commit `a1727fd80dc`, in the history of the branch
`sectarms/germs-order-along-a-spline-edge`: `BoundCarriers::start_on` and
`end_on` hold the record for an edge and a divider alike. The rows
`a_divider_in_a_glued_face_is_on_the_partners_carrier`,
`a_divider_holds_the_faces_its_own_face_is_glued_to` and
`a_divider_clear_of_a_wall_is_on_the_face_its_own_is_glued_to` hold it there.

A body that refuses, or reads a side, at a divider in a glued face makes this
P0.
