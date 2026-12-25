---
id: two-regions-of-one-surface-that-share-no-edge-are-not-counted-together
kind: issue
title: Two seam regions of one sphere or torus that share no edge, each turned round, are not counted together
status: open
opened: 2026-12-25
priority: P1
cost: M
---

Check 6 counts how often the faces of a **seam region** claim their surface:
the faces of one sphere or torus that meet across shared edges
(`crates/topo/src/props.rs`, `read_seam_regions`; the counts are
`geom_brep::props::sphere_region_cover` and
`geom_brep::props::quad::torus_region_cover`). Two regions of one surface
that share no edge are two counts. Each may be claimed once and the two
overlap.

## A body that passes

A torus face's loops encode no side, so a region of one face is sound
whichever way its bit points
(`crates/sweep/tests/a_torus_is_claimed_once.rs`,
`a_lone_torus_face_turned_is_the_rest_of_the_donut`). Two such faces of one
donut on one body are not:

- The donut `R = 1.5`, `r = 0.5` about `y`, united with a prism along `y`,
  `y` from -1 to 1, over the hexagon (-1.8, 0), (-1, -2.5), (1, -2.5),
  (1.8, 0), (1, 2.5), (-1, 2.5) in `x` and `z`.
- The donut's outer side stands out of the prism at the two ends, `x < 0`
  and `x > 0`: two torus faces of one loop each, which share no edge. The
  body measures 28.827 m³.
- Turn both faces' sense bits. Each now says that it is the rest of the
  donut, so between them they claim almost two of it.
- `topo::finish` passes the body, and it measures 14.023 m³ (main with the
  torus's count, ε 1e-9, 2026-12-25).

**With one of the faces turned alone it passes too**, at 21.425 m³ (PR 11092's
review). The turned face is the rest of the torus, and lies over the second
bulge.

The sound body is an everyday one: a union of a prism with a donut that bulges
out of it in two places. No kernel door is known to make either wrong one.

On a sphere the same body needs two regions neither of whose loops encodes a
side: a sphere face that holds a pole off its loop is read by its own area.
Lunes and caps through both poles are the candidates. None has been built.

## What a fix could be

**Not a sum of areas.** Faces of one solid that lie on one surface with their
material on the same side cannot claim more than the whole of it between them.
That catches both bits turned and misses one: the bits then differ, and the
claims come to `W − a + b`, which need not pass `W`.

What settles it is a point: one inside a face of the one region, read against
the faces of the other. The count over each region says that it is claimed once,
so one point for each pair of regions is enough. It needs to know that two faces
lie on one surface where they do not share its key.
