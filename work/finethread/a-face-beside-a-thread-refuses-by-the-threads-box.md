---
id: a-face-beside-a-thread-refuses-by-the-threads-box
kind: issue
title: A flat face that stands clear of a thread, but inside the corner of its box, refuses the cut
status: closed
closed: 2027-01-02
opened: 2026-12-24
priority: P1
cost: M
branch: finethread/wall-clear-of-a-face
---

A tap through a plate that has a step beside the hole refuses
(`BooleanError::CurvedPairUnsupported`, site `ScrewStand`) where the step's
side faces stand in a corner of the thread's box, though they are clear of
the thread. Tried on M6 x 1 (crest radius 3.0 mm), three turns: a step whose
corner is at (2.3, -2.3) mm from the axis, 3.25 mm off it, with its sides at
x = 2.3 and y = -2.3. Each side's plane crosses the thread, so
`geom_brep::screw_stand` reads `Crosses`. The face does not, but
`topo`'s `census::faces_apart` does not part the two. Sides outside the box
(at x = 3.2, or along y = 0 from x = 3.2 on) cut, and with no general route.

The refusal is typed and says to clear the other part from the thread, which
it already is. A pocket's corner beside a tapped hole is an ordinary part.

The wall's own axis and radii (`ScrewNet::radii`) answer it: the wall lies
within a cylinder of the crest's radius, and a flat face stands off that
where its boundary and the foot of the axis on it do.

## Done when

The step above cuts, and holds its exact volume with no general route.

## Closed

A wall's region is now what lies between the two cylinders about its axis that
hold it, over the heights of its boundary (`geom_brep::screw_stand::screw_cover`,
in `topo::cover::face_cover`), and the gate, the sweep and the section walk read a
pair by it. The step cuts and holds its volume
(`crates/sweep/tests/a_part_beside_a_thread.rs`).
