---
id: a-section-ellipse-split-at-the-seam-stores-its-arcs-a-quarter-turn-apart-and-no-corner-reads-them-as-one
kind: issue
title: A section ellipse split at a seam vertex stores its two shared arcs a quarter turn apart, so one_conic says two and the pair refuses Structural at once
status: closed
opened: 2026-12-04
priority: P2
cost: M
closed: 2026-12-06
pr: 8195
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

## Closed (superseded by PR 8129, recorded in PR 8195)

Main's PR 8129 reads two shared arcs that are not one conic, joined G1
with their lean undecided within the band, as one run through the vertex
(`reading_in`'s `OnShared::Both` arm, `runs_through`). The quarter-turned
arcs are such a pair: `one_conic` still says two, by design, and the run
reading reads them on a plane's chart, which the carrier arm needs alone.

- Pinned by
  `injective::presentation_rows::two_shared_arcs_of_an_ellipse_a_quarter_turn_apart_are_read_as_one_run`.
  The quarter-turned halves are read as one run through either vertex,
  nothing past. The control, stated alike, is read as the ellipse.
- On the witness
  (`split_across_a_revolve_seam::a_plane_touching_a_bore_rim_splits_alike_under_either_normal`),
  the 8 asks this row listed no longer refuse at the shared edge. On 8188
  merged with main they refuse further on, typed `Uncertified { Vertex,
  Departure }` at the touch vertex: 49 E and 32 Vertex/Departure, the same
  with or without 8195.

The design question this row asked (read a quarter turn as one conic within
the band) no longer gates any ask. It is left unasked.
