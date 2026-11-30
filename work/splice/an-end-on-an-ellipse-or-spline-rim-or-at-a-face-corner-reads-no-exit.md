---
id: an-end-on-an-ellipse-or-spline-rim-or-at-a-face-corner-reads-no-exit
kind: issue
title: "The off-face reading's exit is read only at an end on line or circle edges with the face on one side: an ellipse or spline rim, a corner whose sides do not place In and Out, or an edge with the face on both sides, keeps today's refusal"
status: open
opened: 2026-11-30
priority: P3
cost: M
---


Filed by `splice/seam-on-edge` (PR 7876) as the disclosed limits of the
exit it added to `topo::boolean::carrier_touch` (`exit`,
`crates/topo/src/boolean/carrier_touch.rs:311`; `tangent_line`,
`carrier_touch.rs:390`). No witness reaches them yet.

## What

An exit is read at a span's end only where, within the reach about it,
every boundary edge of the face is a line or a circle passing within the
band of the end, and the carrier half the reach across places `In` on one
side and `Out` on the other. So these keep the reading they had before
that PR (a cluster beside the end, `off_face` false, the caller's door):

- **an ellipse or a spline rim** at the end (`tangent_line` answers only
  `Line` and `Circle`): a cylinder cut obliquely, or a spline face's
  boundary;
- **an end at a corner whose sides do not place `In` and `Out`**: where
  the carrier `R/2` across the base edge from the corner lands on the
  other edge or in band of it, as at a square corner of a cylinder sheet
  (its rim and its seam line), the sides read no verdict and the exit is
  refused. A corner whose sides do place, as the `1/2` rad kink of
  `an_end_at_a_reflex_kink_charges_the_slack_between_its_edges`, reads an
  exit and charges the angle between the edges' lines over the reach;
- **an edge the face lies on both sides of** (a full-turn sheet's seam,
  `a_full_turn_seam_with_the_face_on_both_sides_reads_no_exit`).

## Owed

For each, a witness where a span leaves the face across such a boundary
tangent to the carrier, and then the reading it owes: a foot and tangent
on the ellipse (its own azimuth reading) or the spline's arc, a sector at
a corner (one inward cone per edge), or nothing for a seam.
