---
id: a-spline-face-at-a-shared-rim-is-read-only-off-one-closed-edge-riding-it
kind: issue
title: rim_wedge reads a spline face's chart at a shared rim only through one closed boundary edge riding the rim; any other spline rim escalates at the normal
status: open
opened: 2026-12-14
priority: P3
cost: M
---


## What

The boolean's shared-rim routing (`classify_shared_rim`,
`crates/topo/src/rim_wedge.rs`) reads a spline face beside a rim off its
chart's jet, at parameters it takes from `rim_image`: the face must ride
the rim on exactly one boundary edge, that edge closed (its start vertex
its end) and storing a pcurve row. A spline face that meets the rim on
an arc, on more than one edge, or on an edge with no stored row reads no
image, so the routing escalates at `WedgeRung::Normal` rather than
reading the wedge.

Before the jet reading this was `RimRouting::SplineFace`, an exemption
by kind, which the boolean refused `TangencyUnsupported`. How often the narrower reading escalates on real booleans is
unmeasured: the census that landed it logged check 4's readings, not the
rim routing's.

## Owed

Read the rim's image on a spline face from whatever boundary edges ride
it (each over its own span), or from a projection onto the face's own
sheet where none does, and a witness boolean with a spline face at a
shared rim on an arc.
