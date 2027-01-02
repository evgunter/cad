---
id: a-prolate-spheroids-carry-back-cancels-by-its-ratio
kind: issue
title: A slender prolate spheroid's edges are read to the square of its ratio in ulps, so sound edges 12 to 20 epsilon apart are undecided at the least epsilon
status: open
opened: 2027-01-02
priority: P3
cost: E
---

`Stretch::back` (`crates/geom-brep/src/props/curved/spheroid.rs`) carries an
offset `v` back as `v + k·(v·k)·(a − c)/c`. On a prolate spheroid of ratio
`κ = c/a` that is `κ·z` less all but `1/κ` of itself. What is left holds the
rounding of `κ·z`, so a height on the sphere is known to some `κ·u`, and as a
distance on the spheroid to some `κ²·u·a`. The stored edge is good to `κ·u·a`.

`edges_apart` (`spheroid/apart.rs`) reads a hole's edge against the rim's
plane by such heights. At 100:1 its enclosure of a gap of 12 ε at ε =
1.37e-12 runs from 9.1 to 14.8 ε, which is in the band, and halving the arcs
does not narrow it. So the face refuses as `VolumeUncomputable`
(`Escalated` on `EdgesApart`). It is sound: nothing wrong passes.

Measured on whole bodies at tier 3, radii 1 by κ, a notch whose top is short
of its rim by 12 ε or more:

- ε = 1.37e-12: none of the sound bodies refuses at 30:1; 12 and 15 ε short
  refuse at 100:1, and 12 to 20 at 300:1. 40 ε short passes at both.
- ε = 1e-9: none to 1000:1. Oblate to 1:1000: none at either, where the
  carry back adds and does not cancel.

With `back` formed as `k × (v × k) + k·(v·k)·(a/c)`, every body at 100:1
passes, and at 300:1 12 and 15 ε short still refuse. So that is the cause at
100:1, and something else is left past it, which was not traced.

`a-large-prolate-spheroids-exact-edge-is-refused-as-off-it` has the same
question wide by the spheroid's size. This is its ratio's share, at `a` = 1.

**True when done.** A height on the sphere is formed from the offset's height
over `κ`, and a body at 100:1 whose hole is 12 ε short of its rim comes to
rest at every ε.
