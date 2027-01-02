---
id: two-threads-in-one-cut-refuse-each-other
kind: issue
title: Two threaded walls refuse each other wherever their boxes overlap, whether or not they meet
status: dispatched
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

## Two pieces of one thread (from LATHE, 2027-01-02)

A thread of two turns cut square in two, at 0.9 of a turn or at one, cannot be
united again: the same refusal, for both hands, turned down first or not, at
1e-9, 1e-6 and 1.37e-12. Their walls meet along the cut's row alone. Whoever adds
an answer for two walls should ask it of these too; the merge door has never been
given a cut wall of a screw, so it is unread there.
