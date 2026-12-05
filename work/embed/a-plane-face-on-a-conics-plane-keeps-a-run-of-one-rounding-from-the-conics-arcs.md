---
id: a-plane-face-on-a-conics-plane-keeps-a-run-of-one-rounding-from-the-conics-arcs
kind: issue
title: a plane section face on an elliptic cut keeps a run of one rounding from the ellipse's arcs, so every pair across them is levered at 1e-16 and splits to the depth floor though the carrier arm signs it
status: dispatched
opened: 2026-12-03
priority: P0
cost: M
refs: [the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs, a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3, two-shared-walls-converging-are-presented-on-one-and-never-parted]
branch: embed/conic-run
---


## Finding

Found by EMBEDCORNER's lane `embedcorner/shared-walls` (2026-12-03),
tracing the witnesses of
`two-shared-walls-converging-are-presented-on-one-and-never-parted`
through the census door (harness `embedcorner/shared-walls-measure`,
`TMPRUN` / `TMPCARRIER`, f64, opt-1 test build).

Tier 3 keeps, per face and shared edge, the face's run from the edge
(`Tier3Facts::edge_run`, kept in `validate.rs` from
`WedgeReach::runs_from_edge`); `extent_of` (`injective.rs`) takes the
lesser of the pair's two runs and `parts` levers the departure at it.
On the plane faces below the kept run from every ellipse arc is one
rounding, so `parts` refuses a departure the carrier arm has already
signed, in every cell, and the pair splits to depth 40.

- `split_section_rings::a_plane_through_a_seam_corner_is_one_section_face_per_half`
  (24 Embedded, 4 Refused): every refusal is a cylinder face against a
  plane section face, `9v1` or `10v3`, across an arc of the cut's
  ellipse (`11v3`, `13v3`, `16v1`, `17v1`, `18v1`, `19v1`). The plane
  face's kept run from each is `2.220446049250313e-16`; the cylinder
  face's is `0.453` (`7v1`) or `1.943` (`3v1`). In the cell pair
  `7v1 × 10v3` the plane's carrier signs the cylinder's presentation at
  a rate of `0.16997` (`Departs::At(Negative, ..)`), and `parts`
  refuses it at the extent `2.2e-16`.
- `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_builds_in_every_op`
  (11 Embedded, 6 Refused): 2 of the 6 are the plane `6v1` against the
  cylinder `7v5` across the ellipse arc `17v3`, the plane's kept run
  `1.3877787807814457e-17`, the cylinder's `0.0455`; both carriers sign
  the other face (rates `0.316` and `0.782`), and `parts` refuses. (The
  other 4 are `a-cell-a-shared-curve-passes-beyond-its-corner-meets-no-run-in-its-columns`.)
- **Not fixed by the near-run unit as it stands.** The same two tests
  on the harness merged with `embed/near-run` at `53ad16522` refuse the
  same asks with the same extents (`2.2e-16`, `1.39e-17`).

**Scope, not attributed.** Across the eleven census tests of
`a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes`
(172 refusals in all), 26 distinct (face, edge) keys kept a run below
`1e-15` (a key names a face of one test's body, so two tests may share one), and which refusals each levers
was not traced.

The raise for a face that spans a closed curve (`wedge_reach::spanned`,
read by `Facts::of`) does not fire on these faces. Not traced: which of
the faces' boundary stations read the run, and whether a face that
does not span the ellipse but has a boundary edge off it (a chord
whose ends are on it) is read by its ends alone. That is the next
step, at `geom_brep::BoundaryStations::run_from` on these faces.

## What a fix needs

The kept run of these faces read as the near-run unit's text states
it: from the shared arc's own span to the nearest part of the face's
boundary that does not meet it, or the face's far side.
