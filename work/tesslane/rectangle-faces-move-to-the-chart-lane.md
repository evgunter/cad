---
id: rectangle-faces-move-to-the-chart-lane
kind: unit
title: an iso-rectangle is a case of the chart lane, and the curved lane and its chart-inverse walk retire
status: open
opened: 2026-11-14
priority: P1
cost: H
design: true
---


Unit 6 of the chart lane (`work/tesslane/plan.md`, The chart lane). Follows unit 4. **This one is Ev's** (`design: true`).

## What it is

An iso-rectangle is the chart lane's case in which every boundary point is on a lattice line. Moving those faces over leaves one reader of a loop's place in its chart (the stored lift; `walk::loop_polygon` re-derives it from carriers, with its own tie rules at poles), one roster of charts, one pole rule and one lattice emitter. `curved.rs`, the chart-inverse walk and its doors retire, and `lane_of` reads the surface kind only. It closes `one-element-grid-axes-drop-schedule` structurally.

## Why it waits for Ev

Everything before this unit turns refusals into meshes and moves nothing the mesh emits today. This unit moves every swept face's mesh: the D9 replay digests, `docs/TESS-BUDGET.md` and the tour pins re-baseline at once. Both designers lean towards doing it and both say the choice need not be made until unit 4 has landed. It also re-cuts `crates/mesh/README.md` `[mesh.sizing]`'s list of lanes, which is ratified text.

It goes to Ev as an `[ev]` PR with one measurement in hand: rectangle faces through the chart lane against the curved lane, triangle for triangle (`tools/tess-meter`). If the chart lane cannot match the curved lane's density on rectangles, the answer is to stop at unit 4.

## On this unit's path (2026-11-14, from the lift measurement)

Five of `crates/mesh/tests/common/`'s hand-built witnesses (keyway, oblique lens, slit, pole-crossing half cap, apex-crossing bowtie) store no pcurves: `Body::loop_lift` answers `LiftGap` on all ten of their loops, and `topo::mint_pcurves` accepts all five. A lane that reads stored lifts refuses them as built, so the rows that use them mint first or move with this unit (`lift_probes::the_unminted_witnesses_store_no_lift_and_mint_one`).

## The curved side of the chord rule reads the classifier, not the row (2026-11-14, from the one chord rule's review)

`mesh::chords::tighten` reads, on a curved-lane face, the iso classifier's image of a circle (`FaceLattice::speeds`, `Reads::Iso`): a rim moves at `(1, 0)` and a meridian at `(0, 1)`, written down rather than read off the stored row. Measured by a reviewer over the mesh suite: 39 059 reads where row and classifier agree; 15 on a sphere face whose row is `Projected`, with speeds `(1.76, 0.71)` or `(0.77, 0.71)`, where the classifier answers a meridian (a tilted circle sized as an iso curve, harmless while that face refuses whole); 544 reads with no row, none of them on a spindle. This unit retires the curved lane, and with it that reader: every face's boundary then reads its stored row's `Pcurve::speed_bound`, and a face with no row is the unminted-witness case above.

## A column the stored lift has exactly and the walk re-derives as dust (2026-11-14, TESSLANE)

Measured by the turned-ball unit (`a-sphere-face-tilted-by-an-ulp-against-its-copies-fails-the-cdt`). On `sweep::test_support::ball_poled_z(√2, 0)`, a revolved ball turned a quarter turn about `x`, the walk reads the u = 0 seam meridian's column as `topo::chart_iso::mid_azimuth`, `atan2(p·v_ref, p·u_ref)` at the meridian carrier's mid point. The turned chart's `v_ref` is `(0, 1, −6.1e−17)`, so `p·v_ref` is an exact zero computed in floats, and it comes out `−6.842e−49`: the column is `u = −4.838e−49`. That is below spade's coordinate floor, and the face refused `Triangulation` until every CDT feed went through `mesh::cdt::spade_point`. The same meridian's stored image on both faces is `Pcurve::Harmonic { u: Angle { phase: 0.0, winding: 0 }, .. }`: the stored lift has the column exactly. Reading the column from there rather than inverting a carrier point is this unit's, and the floor stays under it as the backstop.

- 2026-11-16 — **also behind unit 4b** (`a-boundary-run-on-a-chart-iso-line-gets-a-lattice-line`). Until a face bounded by iso runs sizes at δ on the chart lane, moving a rectangle there would mesh it at the headroom's share of δ and move every curved byte main emits, so the density measurement this row owes Ev has nothing fair to measure before then.

- 2026-11-17 — **also behind unit 4c** (`a-ruled-face-with-a-split-side-meshes-at-the-density-of-the-face-without-it`), and the measurement is owed per chart. On today's chart lane a cylinder or cone rectangle takes 7 to 86 times the rectangle lane's triangles (500 on a slender cone), because the lane lays rows a ruled face does not need; this unit's own rule would answer "stop at unit 4" for a reason unit 4c removes.

- 2026-11-21 (TESSLIE, `tesslie/mesh-iso-family`) — **the classifier reader above is retired, and its 15-row figure was stale.** Re-measured on main `6821ff4aa2` over the whole mesh suite: of 41 340 curved-lane `Reads::Iso` reads, none was on a `Projected` row. The only reads where the classifier and `geom_brep::chart_iso_family` disagreed were 4 in `curved::tests::the_lens_walk_refuses_…`, a unit row that bypasses the router on purpose. The same branch has the curved lane's walk and chord rule read the family the shape door certified (`geom_brep::props::iso_rectangle_sides`, carried on `curved::Rectangle`), so neither calls `topo::chart_iso::classify_kind` any more. What this unit still retires is the lane, not that reader.

- 2026-11-21 (TESSLIE) — the chart-coherence examination is retired: `work/tesslie/chart-coherence-ships-off-and-nothing-schedules-turning-it-on.md`. Nothing in mesh read `classify_kind` already (PR 7235); the function itself is now gone.

- 2026-11-23 — **Units 4c and 4b are closed (PRs 7096, 7526); this unit now waits on the join's split and, behind it, on the unit that sizes every chart at δ.** A cylinder face on the chart lane lays no rows and takes the lane's correction, so the cylinder half of the measurement this row owes Ev could be taken today. The cone, sphere and torus halves could not: the chart lane still sizes those at the headroom's share of δ, and a cone keeps the rows (`a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays`). The unit that deletes the headroom and lets the certificate decide on every analytic arm (`tesslane/certificate-decides`, built, whose row lands with PR 7486) integrates after `the-mesh-cures-a-side-two-faces-can-both-make-three-ways` (PR 7573), so this row is parked on that one until the sizing unit's row is on main, and on the sizing unit from then.
- 2026-12-05 — **The join's split is in (PR 7573); this unit now waits on PR 7615**, the unit that sizes every chart at δ (`a-refused-certificate-adds-a-point-and-no-face-sizes-below-delta`, whose file is on that PR's branch, so the blocker is named here by the PR's number). Its design question is still open and is weighed when PR 7615 lands.
- 2026-12-05 — **PR 7615 is in; nothing gates this row but its own question.** Every chart sizes at δ and the certificate decides, so the measurement this row owes Ev (rectangle faces through the chart lane against the curved lane, triangle for triangle, per chart) can be taken fairly now. It is open, `design: true`: the measurement first, then the designers, then the `[ev]` PR.
