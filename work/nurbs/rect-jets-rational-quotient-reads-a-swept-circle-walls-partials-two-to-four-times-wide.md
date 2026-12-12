---
id: rect-jets-rational-quotient-reads-a-swept-circle-walls-partials-two-to-four-times-wide
kind: issue
title: NurbsSurface::rect_jet's rational quotient encloses a swept circle wall's partials 1.8x (S_u) to 4x (S_v) wider than their sampled range, so the injectivity monotone arm fails adjacent cells of the tour spring until they are 22.5 degrees wide
status: closed
opened: 2026-12-10
closed: 2026-12-10
branch: nurbs/rect-jet-quotient
priority: P1
cost: H
---

## Finding

Filed by EMBEDWALK (`spring-pairs` lane, 2026-12-10) from the trace in
`work/embedwalk/the-projectbox-springs-coiled-wall-spends-the-pair-budget-against-itself.md`
(`## Traced`; probe runs 48525298702 and 48527814072, instrument branch
`embedwalk/spring-pairs-probe`).

The tour's projectbox spring is four quarter-walls of a swept circle
(rational NURBS). The embedding walk spends its pair budget on adjacent
cells within one wall failing `injective::monotone` over their hull:
47,439 splits against 3,022 certified. At a 45° hull 87% of the
failures read monotone off sampled partials (a 9×9 grid of point jets,
close to tight, not a bound); at 22.5° they certify. Against those
samples, `rect_jet`'s `S_u` enclosure is about 1.8× wide and its `S_v`
about 4× (medians). That is the residual slack CLEAR's closed P0
`rect-jet-forms-the-rational-derivative-in-the-absolute-frame` left
after recentring ("below 3.7×").

## Owed

An enclosure of a rational patch's partials over a cell tight enough
that a swept circle wall's 45° cells read monotone, or the measured
reason it cannot be. P1 because the spring's P1 row waits on it (a
blocker takes the band of what waits on it). Re-measure with the
instrument branch above.

## Fixed (2026-12-10, EMBEDWALK for NURBS, branch `nurbs/rect-jet-quotient`)

`rect_jet` now reads `S_u` and `S_v` on each knot cell's meet as the
hull of the coefficient ratios of `N_d/W²` (`quotient_slopes` in
`crates/geom/src/surfaces/nurbs.rs`, on
`geom_core::spline::cell_first_quotients` cut to the meet), met with
the quotient-of-hulls reading it had before (`Real::meet_readings`:
the weaker decoration, and a disjoint pair refused loud). Both readings
are sound, so their meet is too, and it is never wider than either.
Each axis's hull stands or falls on its own.

- **The pin**: `a_swept_circles_partials_over_a_45_degree_cell_are_enclosed_near_their_range`
  (`crates/geom/tests/surfaces/rect_enclosure.rs`), on a quarter torus
  with the spring's wire and coil radii. Every coordinate is within
  `1.25×` its sampled range (worst `1.16×`); the old reading was `1.4×`
  to `15×` (median `4.7×`). A mutant restoring the old reading is red
  on probe run 48609474472.
- **The spring** (`the_round_coils_own_quadrature_is_the_pinned_oracle`,
  instrument `embedwalk/spring-pairs-probe` on current main): before,
  probe run 48609393230 refused `Budget(Pairs)` at 53 s, with 47,439
  adjacent-cell splits against 3,022 certified. After, run 48609443697
  reads **Embedded** at 73 s. It took 45,680 tasks, 16,708 adjacent
  splits and 4,763 certified. The median width against the sampled
  range is now `1.00` on both partials at every hull width. At 45° the
  interval reading fails 4,312 hulls, and the sampled reading fails
  4,301 of the same ones. What is left is the arm's cross term on thin
  45° hulls, not the enclosure.
- **Elsewhere.** `topo`'s
  `a_spline_side_reads_a_plane_off_its_restricted_iso_net` held a witness
  that the centred form reads an axis-aligned wall's side loosely. With
  the tight `S_u` that form reads the side as zero, so the witness moved
  to a wall sheared by `z ↦ z + y`, whose iso reading must also hold
  its exact zero.
- **After review** (final code): the spring reads Embedded in 56.7 s
  (instrument run 48656614706). On the slow sets, sweep's run 48665005546
  fails the same 26 rows as main at the merge base (run 48666697307),
  and none besides. Topo's slow set (run 48656538117) fails main's 7
  (run 48666762362), the iso-net row (fixed after that run; the PR gate
  is green on it), and `link::cone_fuzz` at a fresh seed that reads no
  NURBS. That last is filed on CENSUSREAD as
  `the-cone-fuzz-calls-a-drawn-cone-a-fixture-defect-at-seed-0x91772ce9534bf9d6`.
  The census's `surfaces/nurbs.rs` row reads 20 reads, 2 of them asking.
