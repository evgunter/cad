---
id: a-curved-face-cut-apart-at-a-point-stays-one-face
kind: issue
title: A curved face that its boundary cuts apart at a point stays one face of a boolean's result
status: open
opened: 2026-12-29
priority: P2
cost: M
---

A boolean divides a **planar** face of its result where the face's boundary comes to one
point twice with the face on both sides (`crates/topo/src/boolean/cut_apart.rs`, `next`
skips a face with no plane). The same shape on a cylinder's wall, a cone, a sphere or a
spline is left as the join made it: one face of two regions. (A hole that touches the
outline at one recorded point is joined to it on any surface: `boolean/one_cycle.rs`.)

`loop_crossing::cuts_apart` reads two sectors about one normal, the plane's. On a curved
face the same reading is about the normal at the point, and the sides leave along
tangents, which the corner readings of a curved face (`one_region.rs`, the readers of a
section's corners) already do. Which of a hole's two runs is the island is read by
`Body::planar_run_winding`, which needs a chart's winding there.

No witness found. A bar through a round column, its corners on the column's rims (whole,
half, and at one rim alone), gives a good body in both orders. With a collar and a foot on
the column's ends it does in every order that builds, and the orders in which the column
is united after the bar and the collar refuse, typed: "a corner of the second solid lands
where the other solid touches itself". Those are the orders that leave a planar face
undivided, so a cure of that refusal may bring the first witness.

## Done

When each curved face that a boolean leaves is divided as a planar one is, or refuses
with a sentence that names it.
