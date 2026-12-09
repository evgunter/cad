---
id: a-plane-face-on-a-conics-plane-keeps-a-run-of-one-rounding-from-the-conics-arcs
kind: issue
title: a plane section face on an elliptic cut keeps a run of one rounding from the ellipse's arcs, so every pair across them is levered at 1e-16 and splits to the depth floor though the carrier arm signs it
status: closed
opened: 2026-12-03
priority: P0
cost: M
refs: [the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs, a-spanning-faces-run-is-raised-by-the-question-and-not-kept-by-tier-3, two-shared-walls-converging-are-presented-on-one-and-never-parted]
branch: embed/conic-run
closed: 2026-12-06
pr: 8394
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
read by `Facts::of`) does not fire on these faces, and is not owed:
the faces do not span the ellipse. Traced on 2026-12-05 (below): the
stations are all there, chords' middles included, and the ellipse's
locus read them as zero.

## What a fix needs

The kept run of these faces read as the near-run unit's text states
it: from the shared arc's own span to the nearest part of the face's
boundary that does not meet it, or the face's far side.

## Traced and fixed (2026-12-05, `embed/conic-run`)

Measured on `origin/main` at `6a093035b6`, f64, the gate's test
profile (opt 1), through a census door of the lane's own (the
embedding question asked of every solid at the at-rest door) and a
print of every kept run under `1e-12` with its face's boundary edges,
their stations' readings and a 65-point sampled reading along each.

**Why the run read zero.** Not missing stations: every edge had its
ends and middle, no piece of the ellipse's 64 had no cover (`0` of
`64`), and no boundary edge was uncertified. A centre-held ellipse's
pieces (`Pieced::arcs`) read a point's near distance about the
ellipse's mean circle less half its axes' difference
(`geom::cover`'s `Arc::circle_about`, `NearSide::over`): the annulus
between the semi-axes, over the piece's angle. Every point of these
faces lies between the semi-axes from the centre, so every station
read zero. On the seam corner's `10v3` (semi-axes `5.883` and 1) the
wide chord's middle reads `0` and stands `0.836` off the ellipse.
The pre-cost-pass reading (`run_from_edge_by_covers`, each station
against each piece's whole cover) reads the same zero, so the zero is
this reading's from the start and not the cost pass's.

**The 39 keys under `1e-12` across the eleven census tests**, by kind
(the earlier 26 were counted on the harness base, and named a face of
one test's body):

| kind | keys | where | moved here |
|---|---|---|---|
| a face between the semi-axes of an ellipse it shares an arc with | 27 | `reach_split_gate_window::a_cut_clear_of_the_faces_window_splits` (half sections, arc-arc-chord, arc and two chords), the seam corner, the brick | yes: the gauge |
| a full-turn edge whose ends and middle all lie on the shared circle | 2 | `reach_split_gate_window` (`3v1`, `2v1`: a full circle crossing the shared one at its seam and opposite) | yes: five stations |
| every boundary point on the locus (discs, half-discs on two arcs of one circle, a face on one near-full ellipse arc) | 10 | `reach_split_gate_window`, `bisector_lane_stubs`, `tang_circle_cylinder`, `split_section_rings::a_split_across_a_ringed_wall…` | no: raised at the question by `wedge_reach::spanned` |

No spline turned up below `1e-12`.

**What landed.** In `geom_brep::extent`:
- A station's distance from an ellipse is the greater of the pieces'
  reading and the ellipse's gauge bound `√(h² + σ²(1 − g)²)` (`Gauge`,
  read off the curve's points at `0`, `π/2`, `π`), in `run_from` and
  in `run_from_edge_by_covers` alike. It is a lower bound of the
  distance: `g` is a norm with `g(v) ≤ |v|/σ`, and is 1 on the ellipse.
- Each edge's quarters join its ends and middle as stations.

**Kept runs after.** The seam corner's `10v3` from `11v3`: `0.4597`
(the clause's run is `0.474`, the nearer of the other arc, `0.474`
away, and the far side, `0.836`). The brick's `6v1` from `17v3`:
`0.0461`.

**Verdicts, the census door before and after** (eleven tests):

| test | before | after |
|---|---|---|
| `split_section_rings::a_plane_through_a_seam_corner_is_one_section_face_per_half` | 24 / 4 | 28 / 0 |
| `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_builds_in_every_op` | 13 / 4 | 15 / 2 |
| `reach_split_gate_window::a_cut_clear_of_the_faces_window_splits` | 638 / 52 | 668 / 22 |
| the other eight | unchanged | unchanged |
| all refusals | 146 (26 budget, 120 departure) | 110 (26 budget, 84 departure) |

The brick's two left are `10v1 × 12v1` at the vertex `18v1`
(`a-cell-a-shared-curve-passes-beyond-its-corner-meets-no-run-in-its-columns`).
The 30 that moved in `reach_split_gate_window` all moved by the gauge:
with the old three stations and the gauge, it reads 668 / 22 too. The
five stations move no verdict in the eleven tests; the unit row
`extent::tests::a_closed_edge_crossing_the_shared_circle_runs_to_its_quarters`
holds them.

Residue filed: `the-gauge-reads-a-station-near-an-ellipses-vertex-at-a-fraction-of-its-distance`,
`an-ellipse-arcs-cover-reads-zero-near-distance-anywhere-between-its-semi-axes`,
`no-negative-body-row-reaches-a-run-read-twice-too-long`.
