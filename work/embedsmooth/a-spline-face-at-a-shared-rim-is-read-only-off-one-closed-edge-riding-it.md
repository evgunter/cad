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
agree on is a class only where the bound carries it across every span
(`WedgeRung::Span` otherwise), and a rim is refused `Mixed` only where
its stations prove it.

**No witness.** Review B of PR 9264 asked for a spline shared-rim
witness that exercises `rim_image`. None was found: every loft and
sweep door cuts a circle's wall at its sub-arc joints (the lofted
cylinder's four quarter walls), so no built spline face rides a rim on
one closed edge, and the one probed boolean that shares a rim, the
lofted cylinder on an analytic cylinder of its circle cap to cap, stops
before the rim routing in both orders (`CurvedPierceUnsupported` on the
wall; reversed, `SplineCrossingUnsettled`). `rim_image`'s `Some` path
has no test.

Where the image is read, the routing now routes an agreeing spline rim
by its class wherever the faces' normal bound carries the stations'
crease across every phase-to-phase span
(`a-spline-faces-smooth-edge-walk-carries-no-drift-bound`, 2026-12-15,
`WedgeWalk::bounded_by` with the scalar's lane). A seam or a wedge end
is not carried (`a-tangency-beside-a-spline-face-is-not-carried-across-its-spans`),
and a span the bound does not carry escalates at `WedgeRung::Span`;
both land on `RimRouting::ChartUnread` with `Image` and `Normal`. The
span that runs across the face's own closed edge's ends is boxed as two
arcs and the box joining the image's points there (Review A F2 / Review
B M2 on PR 9344: it was boxed over the rest of the turn), pinned in
geom-brep by `a_rim_span_across_the_faces_own_seam_is_bounded_over_its_own_arc`
with the real lane. Unexercised in topo as before: no built body reaches
the read image.

How often the narrower reading refuses on real booleans is unmeasured:
the census that landed it logged check 4's readings, not the rim
routing's.

## Owed

Read the rim's image on a spline face from whatever boundary edges ride
it (each over its own span), or from a projection onto the face's own
sheet where none does; and a witness boolean with a spline face at a
shared rim, both on one closed edge and on arcs.
