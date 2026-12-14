---
id: a-spline-face-at-a-shared-rim-is-read-only-off-one-closed-edge-riding-it
kind: issue
title: rim_wedge reads a spline face's chart at a shared rim only through one closed boundary edge riding the rim, and no built body reaches that reading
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
an arc, on more than one edge, or on an edge whose image neither is
stored nor derives (`edge_wedge::spline_image`) reads no image, and the
routing reads `RimRouting::ChartUnread`, which the Boolean refuses
`TangencyUnsupported`, as it refused the old by-kind
`RimRouting::SplineFace`. Where an image is read, what its stations
agree on is no class either (`WedgeRung::Span`,
`a-spline-faces-smooth-edge-walk-carries-no-drift-bound`), so today a
spline face on a shared rim reaches a class nowhere, and a rim is
refused `Mixed` only where its stations prove it.

**No witness.** Review B of PR 9264 asked for a spline shared-rim
witness that exercises `rim_image`. None was found: every loft and
sweep door cuts a circle's wall at its sub-arc joints (the lofted
cylinder's four quarter walls), so no built spline face rides a rim on
one closed edge, and the one probed boolean that shares a rim, the
lofted cylinder on an analytic cylinder of its circle cap to cap, stops
before the rim routing in both orders (`CurvedPierceUnsupported` on the
wall; reversed, `SplineCrossingUnsettled`). `rim_image`'s `Some` path
has no test.

Even where the image is read, the routing routes no agreeing spline
rim: the fold's `Span` (and `Image`, `Normal`) all land on
`RimRouting::ChartUnread`, the boolean's `TangencyUnsupported`, so only
`Mixed` and `Lamina` route a spline rim until the drift P1's bound
lands (`a-spline-faces-smooth-edge-walk-carries-no-drift-bound`).

How often the narrower reading refuses on real booleans is unmeasured:
the census that landed it logged check 4's readings, not the rim
routing's.

## Owed

Read the rim's image on a spline face from whatever boundary edges ride
it (each over its own span), or from a projection onto the face's own
sheet where none does; a bound across the spans so the reading can
certify a class; and a witness boolean with a spline face at a shared
rim, both on one closed edge and on arcs.
