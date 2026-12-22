---
id: the-gauge-reads-a-station-near-an-ellipses-vertex-at-a-fraction-of-its-distance
kind: issue
title: the gauge bound on a station's distance from an ellipse reads a station near the ellipse's vertex at a fraction of its distance, so a face whose stations all lie there keeps a run several times short
status: open
opened: 2026-12-05
priority: P3
cost: M
---



## Finding

Found by EMBED's lane `embed/conic-run` (2026-12-05), measuring the
unit `a-plane-face-on-a-conics-plane-keeps-a-run-of-one-rounding-from-the-conics-arcs`.

That unit read a station's distance from an ellipse as the greater of
the mean circle's reading and the ellipse's gauge,
`√(h² + σ²·(1 − g)²)`, `g` the gauge and `σ` the least semi-axis. Since
`embed/cover-gauge` (PR 8493) the gauge lives in the cover itself
(`geom::cover::EllipseGauge`, read by `Cover::arc`'s and
`Cover::arc_of`'s near distance from a point), so its looseness here now
reaches every reader of an ellipse cover's near distance, not tier 3's
run alone; `geom_brep::extent::Locus::distance_below` reads the pieces'
covers and no longer joins a gauge of its own. The bound is exact on the minor axis and on a circle, and
loose near the ends of the major axis, where the ellipse curves
hardest: there `1 − g` shrinks with the distance along the major axis,
while the true distance is set by the curvature.

- `split_section_rings::a_plane_through_a_seam_corner_is_one_section_face_per_half`,
  the section face `10v3` (ellipse of semi-axes `1/cos 1.4 = 5.883`
  and 1): the short chord `14v1`'s middle, at `θ = ±0.239`, reads
  `0.0285` against a true distance of `0.168` (a dense minimum over the
  curve). The face keeps `0.4597` all the same, from the wide chord's
  middle (true `0.836`; the clause's run is `0.474`).
- `band_planar_oblique_fillet::a_brick_through_a_steep_elliptic_end_builds_in_every_op`,
  the end plane `6v1` (an arc over `θ ∈ [0.20, 1.05]` and two chords
  of `0.152` and `0.067`): kept run `0.0461`. Its true run was not
  measured. Neither witness refuses on this looseness: both hold
  after the unit (28/0 and 15/2, the 2 being another row's vertex pair).

## What a fix needs

A tighter lower bound where the gauge is loose: each station read
against the ellipse's pieces by their chords and bulges
(`geom::cover::Cover::arc_of`'s reading, which an arc-held ellipse's
cover already joins with the gauge, or near-run's `Chord`), whose error
is a piece's bulge. The gauge stays within `σ/σ_max` of the distance
everywhere (`geom::cover::EllipseGauge`'s doc), the factor this row
measures at the vertex. Cost: 64 pieces (4 sub-pieces each through
`arc_of`) per station per ellipse edge where today the gauge is a few
flops, at every finish. Worth it only for a body that refuses because
of this looseness; none is known.
