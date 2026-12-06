---
id: an-ellipse-arcs-cover-reads-zero-near-distance-anywhere-between-its-semi-axes
kind: issue
title: a centre-held ellipse arc's cover reads its near distance about its mean circle less half its axes' difference, so every reader of a near distance from an ellipse reads zero anywhere between its semi-axes
status: dispatched
opened: 2026-12-05
priority: P1
cost: M
branch: embed/cover-gauge
pr: 8493
---



## Finding

Found by EMBED's lane `embed/conic-run` (2026-12-05).

`geom::cover::Cover::arc` (an ellipse held at its centre, and every
`Pieced::arcs` piece of one) reads a site's near distance about the
ellipse's mean circle, radius `(a + b)/2`, less its deviation
`(a − b)/2` (`Arc::circle_about`, `NearSide::over`). For a point site
that is the annulus between the two semi-axes over the piece's angle,
so a point anywhere between radius `b` and `a` from the centre reads
near distance zero, however far it stands from the ellipse. On an
ellipse of semi-axes 5.88 and 1 a point 0.836 off it reads zero. It is
an under-read, never past the distance, so a reader that only refuses
on it loses power and certifies nothing wrongly.

The unit `a-plane-face-on-a-conics-plane-keeps-a-run-of-one-rounding-from-the-conics-arcs`
fixed the one reader that made it a refusal on valid bodies, tier 3's
kept far run (`geom_brep::extent::Locus::distance_below`, now the
greater of this reading and the ellipse's gauge). The rest, swept on
`origin/main` at `6a093035b6` with
`distance_range|range_about|nearest_from|span_pieced|oval_clearance`
over `crates/*/src`:

- `geom_brep::oval_clearance` reads the cover from a LINE site, whose
  circle is built another way (`circle_about`'s `Site::Line` arm) and
  is exact at the centre line: not this defect.
- `topo::wedge_reach::RimPieces::crossings` reads `range_along`, a
  support, not a near distance: not this defect.
- `topo::splitting::containment::arc_distance_floor` reads the near
  distance from the edge's cover and then its pieces; each piece of a
  centre-held ellipse is the same annulus over a smaller angle, so a
  point between the semi-axes reads zero there too. It is the clearance
  cell door's and the boolean touch gate's "is this edge clear of that
  point by more than a radius": a zero there declines to clear
  (sound, lossy). `band_planar_oblique_fillet`'s pose row names this
  floor as reading "the ellipse's annulus aside".
- `topo::sphere_region` (the `_` arm reading `arc_cover(..).distance_range(..).0`
  for a non-circle arc): the same zero for an ellipse arc, read as a
  gap that only refuses.
- `topo::cover` (`cover_near` and the boundary meet): face covers; an
  ellipse edge enters only through a face's boundary cover, with the
  same zero.
- near-run's `Chord::curved` (`origin/embed/near-run`, not on main):
  reads a piece's bulge off its chord from the cover's far distance
  about the chord's line, and its near reading collapses where a part
  is nearer than an ellipse piece's bulge; its lane is to read a
  piece's distance through the gauge (`Gauge::distance_below` takes a
  box at a box scalar).

- `topo::boolean::glue` (`crossed`, `curve_beside_a_torus`): an edge
  cover's `range_about(circle).0`, the same zero, read as a possible
  crossing (conservative).
- `sweep::blend::surgery::boxed_reach`: a cover's `distance_range`,
  a bound whose near end has the same zero; its consumer's direction
  was not traced.

Those two came from a second pass over every production file calling
`edge_cover(`, `arc_cover(` or `cover_over(` (31 files), each read
for a distance, `range_about` or `nearest_from`; the rest read
supports, far distances or azimuths.

## What a fix needs

The near reading of `Cover::arc` itself bounded by the ellipse's gauge
(`max` of today's and `√(h² + σ²(1 − g)²)`), so every reader gains it
at once, in `geom::cover`, which no program's paths cover. Its cost is
a few flops per site; its risk is the cover's other readers (support,
far distance), which it does not touch.

## The least eigenvalue of a 2×2 Gram matrix, spelled three times (2026-12-06)

The fix that matters here reads an ellipse's least semi-axis, the
least eigenvalue of `[A B]`'s Gram matrix, and three spellings of it
stand in the tree:

- `geom::cover`'s `gram_low` (`crates/geom/src/cover.rs`, beside
  `gram_top`): the mean less `√(((A − B)/2)² + C²)`, which cancels on a
  thin ellipse and reads it above the true value at `f64`.
- `geom_brep::extent::Gauge::of`: `det` over the greatest eigenvalue,
  the greatest read as `gram_top` reads it. Neither a near circle nor a
  thin ellipse cancels. Its first form read through `trace² − 4·det`,
  which cancels on a near circle (`σ` over by `5·10⁻⁹` at
  `a/b − 1 = 10⁻⁸`, found by review on `embed/conic-run`).
- `crates/geom-brep/src/pcurve_cache/speed.rs`'s `gram_max` (the
  greatest eigenvalue, at `pole_azimuth_speed`).

A second lane is building on the gauge (`embed/near-run`), so the fix
here should give the cover and the gauge one reading of the Gram
matrix's two eigenvalues, the least as `det` over the greatest.

## Dispatched (2026-12-06)

Branch `embed/cover-gauge`, off main, one implementer. Scope: the
cover's own near reading of a centre-held ellipse arc bounded below
by the gauge, in `geom::cover`; one reading of a 2×2 Gram matrix's two
eigenvalues; `Gauge`'s surface kept for `embed/near-run`.

**Review tier: single, FULL** (claims to falsify beside the style
questions), difficulty letter M. A bound from below that readers
certify on is not believed by reading it, and a missed over-read is a
wrong certificate; the change is one function's reading and one
shared spelling, so one reviewer covers it.
