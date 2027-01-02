---
id: a-sketch-joint-a-hair-off-tangent-refuses-the-profile
kind: issue
title: A sketch joint whose turn is in band refuses the profile, though the outline runs on through it
status: open
opened: 2026-12-24
priority: P1
cost: M
design: true
---

**Measured** (main, ε = 1e-9): of 180 outlines of a line into an arc drawn
tangent to it and typed to 8 decimals, 135 refuse as profiles. The three
that were printed all refuse at `Gate::PathJunctionTurn`, "whether the path
turns at this junction is undecided". `crates/profile/README.md`, "Profile
tangency", states it: "The sliver band refuses."

The outline runs on through such a joint, so nothing about the region that
it bounds is undecided. Only whether the joint is a corner or a tangency
is. In a body that question belongs to the operation that needs it
(DESIGN `[edges]`, `crates/topo/README.md`). A joint that folds back on
itself is another matter, since there the turn decides whether there is
anything between its legs.

**The question**: may a sketch joint that runs on stay undecided too? The
profile keeps the class (`JointClass`), so first find who reads it: the
sketch fillet, the `unproven-coincidence` lint, a declared tangency, and
the sweeps, which need it no longer once
`a-joint-a-hair-off-tangent-refuses-the-body` is built. That row does not
wait on this one.

**Rounded rectangles and slots, typed** (2026-12-27, ONEROUND; main, ε = 1e-9,
20,000 of each, radii 0.5 mm to 100 mm, turned by a random angle, every point
rounded). The share that the path door refuses with "whether the path turns at this
junction is undecided":

| the arcs are given by | rounded rectangle, 0.001 mm | 0.01 mm | slot, 0.001 mm | 0.01 mm |
|---|---|---|---|---|
| a bulge | 8.0% | 0.9% | 6.5% | 0.6% |
| a bulge to 4 decimals | 7.7% | 1.4% | not drawn | not drawn |
| three points | 4.8% | 0.5% | 4.4% | 0.4% |
| centre and ends | 2.0% | 0.2% | 1.0% | 0.1% |
| the tangent arc (`tangent`, `arc_to(End)`) | 2.8% | 0.4% | 2.3% | 0.2% |

Finer rounding brings more of them, since the turn then falls into the band from
above. At 0.01 mm the pair pass refuses far more
([`an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root`](an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root.md)).

The door also refuses a joint that it reads as exactly smooth and that no step
declares: up to 0.7% of these shapes, and every one drawn along the axes by an exact
bulge, by centre and ends or by the tangent arc. That is
`docs/PATHS-DESIGN.md` §4 ("Every joint with no turn is a declared tangent joint")
and not this question. Its recourse says to declare it.
