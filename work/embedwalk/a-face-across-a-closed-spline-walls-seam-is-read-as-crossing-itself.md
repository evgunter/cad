---
id: a-face-across-a-closed-spline-walls-seam-is-read-as-crossing-itself
kind: issue
title: A face across a closed spline wall's seam is read as crossing itself
status: open
opened: 2026-12-24
priority: P1
cost: H
---

## Finding

`topo::clearance::embedded` answers `Crosses` on a valid solid. The solid is
`topo::test_support::barrel_solid`: one spline wall that closes in `u`, cut
into two faces by two generators, between two planar caps. The answer names
the wall face against itself, stations `(0, 0)` and `(1, 0)`, distance 0,
both at the point `(1, 0, 0)`.

Asked on main `ca6fa82df0` at ε 1e-9, all eight bodies tried answer so: cuts
`(0.3, 0.95)`, `(0.05, 0.6)`, `(0.25, 0.5)`, `(0.0, 0.5)`, `(0.05, 0.95)` and
`(0.2, 0.7)` on the wall that closes to the bit, and `(0.3, 0.95)` on the
walls whose two ends stand 1e-3 ε and ε/4 apart. A cut on the seam itself does
not help.

It is P1 because the answer is false, where a refusal would only be no
answer. Main's finish asks no embedding question, so there the body finishes;
`embedgate/gate`'s does, and its finish refuses the body with
`BoundaryMeetsItself`. Three tests are red there for it:
`crates/topo/tests/a_face_across_its_walls_seam_at_rest.rs`,
`a_face_across_its_walls_seam_has_its_volume`,
`a_seam_with_a_gap_and_a_period_that_rounds_are_measured` and
`a_face_of_iso_rows_across_its_walls_seam_has_its_volume`.

## Cause

`window_of` (`crates/topo/src/clearance.rs`, its `Surface::Nurbs` arm) gives
every spline face the chart's whole knot domain as its window, wherever the
face lies. The face over `[0.95, 1.3]` of the chart's cover holds the seam
inside it, so `u = 0` and `u = 1` are one point of it. The walk meets that
point as two cells at the window's two ends. They share no edge, so the pair
is read by distance, and the distance is 0 at two stations that both lie in
the face.

An analytic face has no such pair: its window is its own span, laid on across
the turn. `injective::periodic` says that no axis of a free-form chart is
periodic.

## Fix

Read the face in its chart's cover, as the volume does
(`crates/geom-brep/src/props/quad/cover.rs`): the net repeated over the laps
the face touches, the seam's one row the hull of the two boundary rows, over
the span of the face's lifted loops. The closure is
`geom_brep::spline_net_closes`, the one reader of it. The two sides of the
seam are then one patch, and no pair asks for the distance between them.

- **What already reads the cover:** the trim's point reading
  (`spline_trim`'s `Trim::place_at`, every copy of a query a period apart),
  and the face's images, which come off the loop's lift.
- **What does not:** the three stations `crates/topo/src/cell_region.rs` reads
  on the stored chart by `eval_at`, which past the domain answers the boundary
  cell's extension. They take `geom_brep::eval_in_cover`.
- **What must not change:** a wall whose ends come near each other without
  closing keeps two places, and a closure in the band counts as open. A net
  that cannot be repeated is refused, typed.

## Done when

The three tests pass with the question asked, in `u` and in `v`; a wall that
truly crosses itself beside its seam is still not read `Embedded`; and no
body whose splines do not close is read differently.

## Read 2026-12-26 (nothing run)

Do the cause and the list of what reads the stored chart still hold on main?

- The cause does. `window_of` (`crates/topo/src/clearance.rs`), `Surface::Nurbs`
  arm, takes `knot_domain` in both its branches: `Region::Whole` where the
  face's isos run once round the domain (`iso_bounded_domain`), else
  `superset(domain.0, domain.1)`. Neither branch reads where the face's loops
  lift.
- Of the `eval_at` calls outside tests in `crates/topo/src/cell_region.rs`, two
  can meet a spline face: `cell_region_lifted` (the cell's centre) and
  `station_region`. The third, in `witness`, cannot: `witness` returns through
  `side_of_station` first for every surface with a `spline_chart`.
- `geom_brep::eval_in_cover` (`chart_cover.rs`) takes a `T: Decide` surface, a
  chart point and a band. `station_region` has all three; `cell_region_lifted`
  has the lifted `Surface<Interval>` and the band.

## Where it stands, 2026-12-24

PR 10576 reads each wall face in its lap: each of the two alone, and beside
the caps, is `Embedded`, in `u` and in `v`. The whole solid is refused
`Uncertified { Departure }` at a generator its two wall faces share, which is
no matter of the seam
(`two-faces-of-one-spline-wall-are-parted-by-no-separator-at-the-line-that-cuts-them`).
The three tests pass when that lands. This row stays open until they do.

A wall of one face is another matter, and refused, typed: with no edge along
the seam (`a-seamless-face-round-a-closed-spline-wall-is-refused-by-the-embedding-question`),
and cut once off it
(`a-face-wrapped-once-round-a-closed-spline-wall-is-refused-at-its-own-cut`).
