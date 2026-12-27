---
id: two-regions-of-one-surface-that-share-no-edge-are-not-counted-together
kind: issue
title: Two seam regions of one sphere or torus that share no edge, each turned round, are not counted together
status: parked
opened: 2026-12-25
priority: P1
cost: M
blocked_on: [the-at-rest-gate-certifies-embedding]
---

Check 6 counts how often the faces of a **seam region** claim their surface:
the faces of one sphere or torus that meet across shared edges
(`crates/topo/src/props.rs`, `read_seam_regions`; the counts are
`geom_brep::props::sphere_region_cover` and
`geom_brep::props::quad::region_cover_by_area`). Two regions of one surface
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

## Parked on the embedding gate, 2026-12-25

`docs/DESIGN.md` `[topology.tiers]` gives this search to the embedding question
alone: "it is the one search for an unstated meeting, on every surface kind,
within one solid and between two", and where two faces share an area no tie of
theirs says so. Two faces of one torus that lie over each other and share no
edge are such a meeting. A count or a point of check 6's own would be a second
search for it, and would go again when the gate asks the question
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`).

**Measured: the question reads the wrong bodies, and does not yet accept the
sound one** (main `40be0580752`, ε 1e-9, 65,536 pairs, the depth floor of 40;
`crates/sweep/examples/two_torus_regions_probe.rs` on
`scalar/probe-two-torus-regions`).

| body | all its faces | its two torus faces alone |
|---|---|---|
| sound, 28.827 m³ | `Refused`: `Uncertified`, `Departure`, a prism plane and a torus face at the edge they share | `Embedded` |
| both bits turned, 14.023 m³ | `Crosses`, a prism plane and a torus face | `Crosses`, 6.7e-16 m apart |
| one bit turned, 21.425 m³, either | `Crosses`, a prism plane and a torus face | `Crosses` |

The sound body's refusal is of the kind that
`work/embedchart/a-torus-face-is-stuck-at-a-vertex-of-its-section-with-a-plane.md`
holds.

**Closes when** the gate asks the question, refuses the wrong bodies above, and
accepts the sound one. The bodies are the rows to write.
