---
id: a-hole-through-a-round-wall-stops-the-fillet-of-its-upright-edges
kind: issue
title: "blend: a hole through a round wall stops the fillet of the wall's upright edges, however far off it is"
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [a-corner-of-three-requested-edges-with-a-round-rim-builds-no-patch]
---

A half-disc plate with a hole through its round wall refuses to round its
upright edges, alone or with every other edge: `UnsupportedChain`, "a ruled
band's support face carries a ring, which its curved support cannot carry
through" (`open::ruled::curved_supports_ringless`). The hole may stand in the
middle of the wall, 0.9 m from either edge with a radius of 0.1 m asked for.
The top rim alone builds past the same hole, and so do the uprights where the
hole goes down through the flat faces.

Measured 2026-12-25 at ε 1e-9 on a half disc of radius 1 and height 1, with a
round hole and with a square one, both through both walls.

**What it takes.** A planar support's rings are carried through and metered
against the strip that the band takes (`surgery::strip_clearance`'s arms,
`ring_clearance_pass`); a curved one's are refused unread. The round links'
bands read theirs (`blend_partial_revolve_rims`'s drilled boss), so what is
missing is the strip along a ruling of a cylinder: bounded by the edge and
the trimline, both rulings, it is a range of one angle about the axis, and a
ring's cover gives its own.
