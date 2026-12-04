---
id: a-section-ellipse-split-at-the-seam-stores-its-arcs-a-quarter-turn-apart-and-no-corner-reads-them-as-one
kind: issue
title: A section ellipse split at a seam vertex stores its two shared arcs a quarter turn apart, so one_conic says two and the pair refuses Structural at once
status: open
opened: 2026-12-04
priority: P2
cost: M
---


## Finding

Found by the two-shared-arcs unit (`embedcorner/two-shared-arcs`), tracing
`split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`
through the census door (`TMP_LENS`, `TMP_BOTH` on
`embedcorner/two-shared-arcs-measure`).

The section plane cuts the tube's **outer** wall in an ellipse (semi-axes
`1` and `1.0203…`), split at the wall's seam vertex. Two consecutive arcs are
shared by the outer wall and one section piece (e.g. `15v3` and `18v1` at
`7v3`; `9v7` and `25v1` at `11v1`). `corner_of` makes them a `Corner::both`,
but `both_arcs` refuses it: `continues` fails because `one_conic` says the
two carriers are two conics. They are one ellipse stated two ways, one with
`u_ref` along the minor axis, the other a quarter turn on with `u_ref` along
the major axis and the semi-axes swapped. A quarter turn rounds
(`geom::Ellipse::restatements`' doc), and `one_stated_conic` reads nothing a
rounding apart as one, by design. So the pair is `Structural` at the seam
vertex on both faces and refuses at once, after 6 discharges.

## Evidence

- 8 asks of that row refuse `Uncertified { Edge(15v3 | 9v7), Departure }`
  after 6 discharges, before and after the unit (they were 8 of the 24 its
  parent row listed).
- The carriers, `15v3`: `u_ref (1, 0, −6e-17)`, `semi_u 1`,
  `semi_v 1.0203388449411928`; `18v1`: `u_ref (−6e-17, −0.1987, −0.9801)`,
  `semi_u 1.0203388449411928`, `semi_v 1`; one centre and one axis.

## What a fix needs

Either the split stores every arc of one section ellipse on one statement
(where its arcs come from, the plane–cylinder section, not this reading);
or `one_conic` reads a quarter-turn restatement as one conic within the
band, which would be a new ε concession beside `one_stated_conic`'s
"nothing a rounding apart is one", so a design question for Ev.
