---
id: an-ellipse-arcs-cover-reads-zero-near-distance-anywhere-between-its-semi-axes
kind: issue
title: a centre-held ellipse arc's cover reads its near distance about its mean circle less half its axes' difference, so every reader of a near distance from an ellipse reads zero anywhere between its semi-axes
status: closed
opened: 2026-12-05
priority: P1
cost: M
branch: embed/cover-gauge
pr: 8493
closed: 2026-12-06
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
kept far run (`geom_brep::extent::Locus::distance_below`, then the
greater of this reading and the ellipse's gauge; since 2026-12-06 the
cover's own reading carries the gauge, below). The rest, swept on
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
  thin ellipse and reads it above the true value at `f64` (measured
  below: up to `+2.4·10⁻³` relative on an orthogonal pair, `×93` on a
  sheared one).
- `geom_brep::extent::Gauge::of`: `det` over the greatest eigenvalue,
  the greatest read as `gram_top` reads it. Neither a near circle nor a
  thin ellipse cancels where `A ⊥ B`, which every carrier hands it; a
  `det` read off the Gram entries cancels on a sheared pair as the
  mean less the root does (below). Its first form read through `trace² − 4·det`,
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

## Measured and landed (2026-12-06, `embed/cover-gauge`, PR 8493)

**The least semi-axis.** Decimal-exact oracle, 300 random orientations
per cell, the worst relative excess of `σ_min` at `f64`:

| pair | b/a | mean less root | Gram `det`/top | `|A×B|`/top |
|---|---|---|---|---|
| orthogonal | 1e-6 | +1.7e-5 | +2.3e-16 | +3.4e-16 |
| orthogonal | 1e-7 | +2.4e-3 | +1.9e-16 | +2.9e-16 |
| orthogonal | 1e-8 | +5.4e-2 | +2.0e-16 | +3.4e-16 |
| orthogonal | 1e-9 | reads 0 | +2.2e-16 | +3.3e-16 |
| `B` + 3·`A` | 1e-8 | ×8.4 | ×5.0 | +2.0e-8 |
| `B` + 3·`A` | 1e-9 | ×93 | ×59 | +1.8e-7 |

So the one reading, `geom::cover::semi_axes(x, y) -> (top, low)`, takes
the two vectors and reads the least as `|x × y|` over the greatest
(Lagrange: the Gram determinant is `|x × y|²`). `gram_low` is gone; its
readers (`OffAxis::of` → `Cover::wall`'s inner level and
`Tube::shell_inner`) read `semi_axes`, on a frame's `u_ref` and
`v_ref` off its axis, an orthonormal pair, where every form is exact.
`gram_top` stays for `Tube::reaches`, whose third entry is a bound and
not a dot product. `speed.rs`'s `gram_max` stays apart: it is
certification arithmetic in a certification-doors importer, the
question GERM's
`the-largest-gram-eigenvalue-of-a-harmonic-is-spelled-in-three-files`
holds (evidence added there).

**The gauge lives in geom** (`geom::cover::EllipseGauge`), and both
covers of an ellipse read it from a point: a centre-held arc
(`Cover::arc`, every `Pieced::arcs` piece) through its frame, from its
centre; an arc-held one (`Cover::arc_of`, `HeldArc`) through
`Ellipse::gauge_at` at its window's middle, its axes read off the
ellipse's points at `0`, `π/2` and `π`. The near reading from a point is
the greater of the cover's own and the gauge's, two true bounds. The
join in `extent::Locus::distance_below` and the struct `extent::Gauge`
are gone.

Read from a derived centre, the arc-held gauge over-read a point ON a
far short arc (semi-axes `2.2·10⁷`, the anchor 41 from the origin) by
`6·10⁻⁹`, and read from a rounded `(cos θ, sin θ)` its constant
`cos² + sin² − 1` (`~10⁻¹⁶`, scaled by `σ = 2.2·10⁵`) by 2700 ulps of
the arc's scale: both caught by
`cover::tests::held_arc_sweep::an_arc_held_cover_holds_its_stored_arc_over_every_window`.
So the gauge reads `1 − g` from offsets off its base point, with that
constant held exactly (`0` on the ellipse, `−1` at the centre).

The row's point: semi-axes 5.88 and 1, `(0, 1.836)`, reads `0.836`
(was 0), held either way, cover and pieces, at `f64` and `Interval`
(`cover::tests::gauge_rows::a_point_between_the_semi_axes_reads_its_distance`).
The reading is within `σ/σ_max` of the distance everywhere
(`an_arcs_near_reading_is_under_the_distance_and_within_its_factor`).


## Review fix pass (2026-12-06, PR 8493)

The review (single, full, on `161d091996`) found the arithmetic sound and
one gate red (the bare-rounding census, fixed first). Taken:
- The arc-held gauge reads the stored `u_ref·a` and `v_ref·b`, not
  differences of three points: σ was `6.6·10⁻⁸` relative over at
  `|o|` `3.7·10⁴`, `a` 20, `b` `2·10⁻⁵`, and is now within 2 ulps of `b`.
- `EllipseGauge::through` takes an angle; `new` reads from the centre;
  each holds its own `k`. The reading is capped by a distance from
  above, so an undecided determinant at `Interval` certifies with a
  finite high end.
- No part of the gauge is public on main (`pub(crate)`): `embed/near-run`
  adds back what it reads, with its rows.
- A topo reader row each for the two balls the cover alone now clears;
  `topo::cover::holds_points` traced (a large reading drops the cover;
  an ellipse arc reaches it only inside a hull that holds every stored
  vertex as a point, so it cannot move a verdict).
- Filed: `a-cones-surface-is-covered-as-its-solid-frustum-so-a-point-inside-reads-zero-near-distance`
  (P2) and `injectives-monotone-reads-a-least-eigenvalue-as-the-mean-less-the-root`
  (P4), both on EMBED.

## Closed (2026-12-06 21:29Z)

Landed as PR 8493 (merge `a78d27a41e`, head `ee092ecc33`). An ellipse
arc's cover reads its near distance from a point as the greater of its
own reading and the ellipse's gauge (`geom::cover::EllipseGauge`,
centre-held from the centre, arc-held from the window's middle point
with the stored axis vectors); the least semi-axis has one reading,
`|x × y|` over the greatest. `geom_brep::extent::Gauge` is deleted.
Residue, each its own file: `a-cones-surface-is-covered-as-its-solid-frustum-so-a-point-inside-reads-zero-near-distance`
(EMBED, P2), `injectives-monotone-reads-a-least-eigenvalue-as-the-mean-less-the-root`
(EMBED, P4), BAND's `piece-distance-reads-an-ellipses-near-distance-as-zero-inside-its-major-axis-ball`,
GERM's `ring-paths-coplanar-apart-reads-an-ellipse-as-its-annulus`.
