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
