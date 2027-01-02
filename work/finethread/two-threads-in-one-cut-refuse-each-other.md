---
id: two-threads-in-one-cut-refuse-each-other
kind: issue
title: Two threaded walls refuse each other wherever their boxes overlap, whether or not they meet
status: closed
closed: 2027-01-02
opened: 2026-12-26
priority: P2
cost: M
branch: finethread/wall-clear-of-a-face
---

The boolean gate asks `geom_brep::screw_stand::screw_stand` how a screw's
wall stands to each face of the other operand that its box may meet
(`crates/topo/src/boolean/reduce.rs`, `first_unsupported_pair`). A plane and
a cylinder have an answer. Another screw's wall, a cone, a sphere, a torus
and a spline have none, so such a pair refuses
(`BooleanError::CurvedPairUnsupported`, site `ScrewStand`) as soon as
`census::faces_apart` does not part the two by their boxes.

So a plate that already has one threaded hole refuses a tap whose thread
leans, or a second tapped hole so near the first that the boxes of the two
threads overlap at a corner, though the threads are clear of each other. The
message says to sweep the two as one or to keep them farther apart. That was
read off the gate; what was run is two threads that do cross, which refuse.

**What answers most of it is in hand**: a wall lies between two cylinders
about its own axis (`ScrewNet::radii`). Two walls are clear of each other
where their axes stand farther apart than the two outer radii, over the
heights that the walls span, and a wall is clear of a sphere, a cone or a
torus on the same terms.

## Done when

Two taps side by side, their threads clear of each other and their boxes
overlapping, are both cut from one plate with no report of a general route,
and two that meet still refuse.

## Closed

The reading of `a-face-beside-a-thread-refuses-by-the-threads-box` answers it:
two taps whose boxes overlap are cut from one plate, and so is a part with a
ball's dimple or a countersink beside the tap
(`crates/sweep/tests/a_part_beside_a_thread.rs`). Two threads whose crests'
cylinders overlap still refuse, whether or not the threads themselves meet.
