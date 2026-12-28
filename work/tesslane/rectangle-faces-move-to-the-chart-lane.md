---
id: rectangle-faces-move-to-the-chart-lane
kind: unit
title: an iso-rectangle is a case of the chart lane, and the curved lane and its chart-inverse walk retire
status: closed
opened: 2026-11-14
priority: P1
cost: H
branch: tesslane/rectangle-faces
closed: 2026-12-07
pr: 8613
---


Unit 6 of the chart lane (`work/tesslane/plan.md`, The chart lane). Follows unit 4.

## What it is

One lane meshes every non-planar face, and it reads the face's place in its chart from the stored lift. Today three things are written twice: the lattice a chart lays (`curved::grid_counts`, and again `chart_table::AnalyticRow::lattice_rows` with `trimmed::repeat_columns`); a loop's place in its chart (the stored lift, and again `walk::loop_polygon`, which inverts the chart at carrier points with its own tie rules at poles); and how a triangle's winding is held outward (the curved lane by construction, reading nothing; the chart lane by reading each triangle's normal against its face's outward normal and curing a fold). After this unit each is stated once.

- **Route:** a plane, or the chart lane. `curved.rs`, `walk::loop_polygon`, `pole_columns`, `grid_counts`, the `Rectangle` token and the split-side route fact go. Every boundary reads its stored row.
- **Two emitters in the lane.** A cylinder or cone face whose lift is two rows (its rims, or a rim and the apex) is walked (`mesh::ruled_walk`): a bare straight side is a side with no point on it. Every other face takes the lattice. The shape is read from the lift's image forms, not from carrier kinds.
- **The chart table states once:** the steps from each chart's cell bound; the pole guard (no vertex at two chart places with exactly one column between them), cured by the least column count that clears it; a floor of one row for a strip whose boundary lies on one meridian.
- **One read of a triangle's winding against its surface**, on every face, against the face's outward normal at each stored corner (`validate::folded`), a corner with no normal skipped by the singular flag the emitting lane notes.
- **Refusals.** A loop that winds its chart refuses in one place, the lift's door (`DomainUnread { OuterOpen }`). A face with no stored row refuses typed (`DomainUnread { Gap }`); the finish stores every row, so only an unfinished body reaches that.
- **The page.** `crates/mesh/README.md` `[mesh.sizing]`'s rim-chord bullet names the curved lane's own reader (an iso circle moving at unit speed along its axis). With this unit that reader goes and the bullet's last sentence reads: "The image is the face's stored row, whose speed is `geom_brep::Pcurve::speed_bound`."

It retires the curved lane's members of `one-element-grid-axes-drop-schedule`; the chart lane's member (`trimmed::lattice_candidates` with computed columns and no row) stays on that row.

**Not this unit:** what a cone face the walk does not take should lay (`a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays`); a seamless cylinder or cone band, which stays refused, in one place; a rectangle emitter kept as a fast path, which can be added later with a measurement in hand.

## Acceptance

A rectangle's triangle count before the join's split differs from the curved lane's today only where the cause is named, and is greater only where the page requires it; no face of a body valid at rest that the curved lane meshes is refused. Where a face fails the first, the arm that breaks the page is fixed for every face it takes; where one fails the second, the question is whether validity admits it.

"The page requires it" means a promise of the page (`[tolerance.chordal]`'s δ, `[mesh.winding]`'s outward and resolved) shown broken by the curved lane's mesh of that face, with the triangle named.

What the measurement below already holds the unit to:

- the thin lemon meshes (`a-thin-lemon-rectangle-on-the-chart-lane-leaves-a-chord-segment-uncovered`);
- the chart lane's fold read is fixed (`the-fold-census-reads-its-normal-off-the-triangles-patch-on-a-thin-tube`, its own row and PR ahead of this unit), so that the thin torus at a δ above its tube radius (`review_m2_pr6_errors`'s `extreme_torus`, radii 10 and 0.05) takes no extra triangles and does not refuse. Both lanes lay the same lattice there; the chart lane's fold census then adds 146 to 474 points (2.5 to 7.6 times the triangles at δ 0.18 to 0.7) and refuses `FoldedTriangle` at δ 3. The cause, measured: the census takes the carrier's normal at the foot of the triangle's flat centroid on the whole carrier (`trimmed.rs`'s emit pass, `chart_table::AnalyticRow::outward`, `geom_brep::implicit_outward_normal`); where a chord's sag exceeds the tube radius that foot is on the far side of the tube, and a sound triangle reads folded. With the normal read at the image of the triangle's chart centroid the chart lane takes the curved lane's count at every δ from 3 to 0.09. It reaches every torus and spindle face the chart lane takes on main at such a δ;
- the pole guard takes the least count (`the-chart-lanes-pole-guard-doubles-its-columns-where-one-more-clears-it`, its own row and PR ahead of this unit).

Tier: dual review, letter H. Reason: it moves every curved rectangle to another lane and retires the lane that meshed them, a broad change that is hard to take back, on the code that meshes most curved faces of every body.

## The measurement (2026-12-05)

Branch `tesslane/rectangle-measure` @ `d320a346190`, tables under `measure/rectangle-lanes/`; it does not merge. Switches send each face the route hands the curved lane to the chart lane, and a shadow run records both lanes per face, at δ, 2δ and δ/2, over `mesh`, `sweep`'s meshing modules, the tour's budget bodies and the wild corpus. Every mesh both lanes made is closed, wound and within δ. Triangles on the chart lane over triangles on the curved lane, per face at δ:

| chart | faces (`mesh`, `sweep`) | chart lane over curved lane | cause of a difference | what is right |
|---|---|---|---|---|
| cylinder, on the walk | 2,930 and 2,502 | 1 on every face | | |
| cone, on the walk | 643 and 195 | 1 on every face | | |
| cone, on the lattice instead | 643 | median 11.5, total 29 | the lattice's cone rows; with them off, 1 on 597 faces, one fold-guard row on 44 full-turn frusta (up to 1.9), and 2 short bands refuse `DevelopedMerge` | a two-row face is walked |
| spindle | all | 1 on every face | | |
| sphere | 85 pole faces at 1.33, the rest 1 | 4 columns against 3 | one pole guard, cured by doubling (`repeat_columns`) on one lane and by the least count (`pole_columns`) on the other; stepping by one makes every sphere face equal | the least count |
| torus | 7 fillet quarter-bands at 0.67; one thin torus at 2.5 to 7.6 (above); the rest 1 | on the bands, 2 rows against 3 | the curved lane's window, inverted from carrier points, spans a quarter turn plus 5.6e-14, and a step of exactly π/4 ceils it to 3 rows; the lift stores π/2 exactly | the chart lane |

- **After the join's split a count follows the triangulation's diagonals.** `join::tests::every_lane_reads_the_pieces_of_its_split` runs with every inside side split (`join::tests::FORCED`); its torus band takes 4 more triangles on the chart lane at every δ (302 against 298), with the same lattice nodes on both lanes and two more split sides. It is the only count in `mesh` or `sweep` at δ that differs for this reason.
- **Time**, chart lane over curved lane, median per face: 0.3 to 0.5 on the walk; 1.1 to 1.25 on a sphere or torus; 1.5 on a spindle.
- **Faces the curved lane meshes and the chart lane refuses**, at δ: the thin lemon's spindle faces (valid at rest; the lattice lays no row on a strip whose boundary is one meridian seen at both ends of the chart, so every triangle joins copies of one vertex and is dropped); the torus at δ at or above its tube radius (`FoldedTriangle`; valid at rest, tiers 1 to 3); `patch_memo`'s re-charted and sense-flipped cylinders (both invalid at rest: `Unminted`, `CurvedSenseInverted`).
- **Every other refusal is shared.** 47 of the 48 face rows whose outer loop winds its chart (`OuterOpen`) refuse on the curved lane too, as `MeridianFreeCurvedFace`, `SingleColumnCurvedFace`, `UnsupportedCurvedDomain` or `Triangulation`; every body behind them is hand-built and invalid at rest.
- **The last runs (2026-12-06, `tesslane/rectangle-measure` @ `53d2a226ca2`).** The tour with ruled rectangles walked: 129 of 133 cylinder rectangles and all 26 cone rectangles walked, every one at the curved lane's count (the shadow run stopped at the project box scene, 477 cells in, cause not found). The whole tess-budget sheet with rectangles on the chart lane and the pole count stepped by one: 24 of 1,585 rows move, all sphere pole faces, 414,322 triangles to 414,370. A short cone band (`split_rulings`'s `turned`: radius 200, height 5e-5, half-angle 1°) is valid at rest; the lattice arm refuses it `DevelopedMerge` and the walk meshes it at the curved lane's count. The forced-split torus band's 4 triangles: same boundary and lattice points on both lanes, and the join splits 4 sides of the chart lane's patch against 2. An allocation abort the lane had reported in `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` was its own memory cap: that test never meshes, and passes without the cap.
- **Pins:** 28 of `mesh`'s 589 rows fail with rectangles on the chart lane and ruled ones walked. They are the rows this unit re-baselines or retires with the curved lane, and the conditions above.

## On this unit's path (2026-11-14, from the lift measurement)

Five of `crates/mesh/tests/common/`'s hand-built witnesses (keyway, oblique lens, slit, pole-crossing half cap, apex-crossing bowtie) store no pcurves: `Body::loop_lift` answers `LiftGap` on all ten of their loops, and `topo::mint_pcurves` accepts all five. A lane that reads stored lifts refuses them as built, so the rows that use them mint first or move with this unit (`lift_probes::the_unminted_witnesses_store_no_lift_and_mint_one`).

## The curved side of the chord rule reads the classifier, not the row (2026-11-14, from the one chord rule's review)

`mesh::chords::tighten` reads, on a curved-lane face, the iso classifier's image of a circle (`FaceLattice::speeds`, `Reads::Iso`): a rim moves at `(1, 0)` and a meridian at `(0, 1)`, written down rather than read off the stored row. Measured by a reviewer over the mesh suite: 39 059 reads where row and classifier agree; 15 on a sphere face whose row is `Projected`, with speeds `(1.76, 0.71)` or `(0.77, 0.71)`, where the classifier answers a meridian (a tilted circle sized as an iso curve, harmless while that face refuses whole); 544 reads with no row, none of them on a spindle. This unit retires the curved lane, and with it that reader: every face's boundary then reads its stored row's `Pcurve::speed_bound`, and a face with no row is the unminted-witness case above.

## A column the stored lift has exactly and the walk re-derives as dust (2026-11-14, TESSLANE)

Measured by the turned-ball unit (`a-sphere-face-tilted-by-an-ulp-against-its-copies-fails-the-cdt`). On `sweep::test_support::ball_poled_z(√2, 0)`, a revolved ball turned a quarter turn about `x`, the walk reads the u = 0 seam meridian's column as `topo::chart_iso::mid_azimuth`, `atan2(p·v_ref, p·u_ref)` at the meridian carrier's mid point. The turned chart's `v_ref` is `(0, 1, −6.1e−17)`, so `p·v_ref` is an exact zero computed in floats, and it comes out `−6.842e−49`: the column is `u = −4.838e−49`. That is below spade's coordinate floor, and the face refused `Triangulation` until every CDT feed went through `mesh::cdt::spade_point`. The same meridian's stored image on both faces is `Pcurve::Harmonic { u: Angle { phase: 0.0, winding: 0 }, .. }`: the stored lift has the column exactly. Reading the column from there rather than inverting a carrier point is this unit's, and the floor stays under it as the backstop.

- 2026-11-16 — **also behind unit 4b** (`a-boundary-run-on-a-chart-iso-line-gets-a-lattice-line`). Until a face bounded by iso runs sizes at δ on the chart lane, moving a rectangle there would mesh it at the headroom's share of δ and move every curved byte main emits, so the density measurement this row owes Ev has nothing fair to measure before then.

- 2026-11-17 — **also behind unit 4c** (`a-ruled-face-with-a-split-side-meshes-at-the-density-of-the-face-without-it`), and the measurement is owed per chart. On today's chart lane a cylinder or cone rectangle takes 7 to 86 times the rectangle lane's triangles (500 on a slender cone), because the lane lays rows a ruled face does not need; this unit's own rule would answer "stop at unit 4" for a reason unit 4c removes.

- 2026-11-21 (TESSLIE, `tesslie/mesh-iso-family`) — **the classifier reader above is retired, and its 15-row figure was stale.** Re-measured on main `6821ff4aa2` over the whole mesh suite: of 41 340 curved-lane `Reads::Iso` reads, none was on a `Projected` row. The only reads where the classifier and `geom_brep::chart_iso_family` disagreed were 4 in `curved::tests::the_lens_walk_refuses_…`, a unit row that bypasses the router on purpose. The same branch has the curved lane's walk and chord rule read the family the shape door certified (`geom_brep::props::iso_rectangle_sides`, carried on `curved::Rectangle`), so neither calls `topo::chart_iso::classify_kind` any more. What this unit still retires is the lane, not that reader.

- 2026-11-21 (TESSLIE) — the chart-coherence examination is retired: `work/tesslane/chart-coherence-ships-off-and-nothing-schedules-turning-it-on.md`. Nothing in mesh read `classify_kind` already (PR 7235); the function itself is now gone.

- 2026-11-23 — **Units 4c and 4b are closed (PRs 7096, 7526); this unit now waits on the join's split and, behind it, on the unit that sizes every chart at δ.** A cylinder face on the chart lane lays no rows and takes the lane's correction, so the cylinder half of the measurement this row owes Ev could be taken today. The cone, sphere and torus halves could not: the chart lane still sizes those at the headroom's share of δ, and a cone keeps the rows (`a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays`). The unit that deletes the headroom and lets the certificate decide on every analytic arm (`tesslane/certificate-decides`, built, whose row lands with PR 7486) integrates after `the-mesh-cures-a-side-two-faces-can-both-make-three-ways` (PR 7573), so this row is parked on that one until the sizing unit's row is on main, and on the sizing unit from then.
- 2026-12-05 — **The join's split is in (PR 7573); this unit now waits on PR 7615**, the unit that sizes every chart at δ (`a-refused-certificate-adds-a-point-and-no-face-sizes-below-delta`, whose file is on that PR's branch, so the blocker is named here by the PR's number). Its design question is still open and is weighed when PR 7615 lands.
- 2026-12-05 — **PR 7615 is in; nothing gates this row but its own question.** Every chart sizes at δ and the certificate decides, so the measurement this row owes Ev (rectangle faces through the chart lane against the curved lane, triangle for triangle, per chart) can be taken fairly now. It is open, `design: true`: the measurement first, then the designers, then the `[ev]` PR.

## Closed (2026-12-07, PR 8613)

Every face that is not a plane meshes on the chart lane from its stored
lift; `curved.rs` and the walk that fed it are gone, and
`tessellate::route_of` is the one place a lane is decided. The PR's
description is the account of the change and of every count; what
follows is the acceptance, as measured.

- **Counts.** A strict two-sided join of the per-face census, the
  retired lane (`5aa54eaf2d`) against the fix pass, over `mesh`
  (154,264 keys), `sweep` (92,187) and the tour (4,818, every face
  equal): no rectangle face is greater. Fewer: 50 torus faces (the
  fillet quarter-bands lay 2 rows where the retired lane laid 3), and
  69 + 14 walked cylinder faces that are equal face for face between
  main and the head, so main moved them through rims they share with
  sphere faces it re-chorded.
- **Greater, where the page requires it.** A reviewer's own
  differential (11,382 meshes, retired lane against the head) has 17
  faces greater, all thin-lemon wedges at δ 3 (2 triangles to 6 or
  12): the retired lane's mesh of them was folded at the poles
  (`[mesh.winding]`), and the fold cure adds the points. The first
  review's MAJOR was faces greater with no such cause (a boss's sphere
  face 26 → 40): the lane read a traversal's corners off its image's
  ends, an ulp off the lift's, and a row count ceiled over it. Corners
  are the lift's now (`Lift::joint_point`, `Lift::exit_point`), pinned
  by `a_rim_corner_is_the_lifts`.
- **Refused now**, of faces the retired lane meshed: bodies invalid at
  rest only (the strutted cap, whose outer loop is open; the slit
  witness's complement; two hand-built unmintable witnesses). Every
  `MeridianFree`, `SingleColumn` and `UnsupportedCurved*` refusal is
  `DomainUnread { OuterOpen | Gap }` at the lift's door.
- **Meshes now:** the split-child torus faces the retired shape door
  could not parse, and the seam-cornered notch's neighbour
  (`a-seam-cornered-cylinder-notchs-rectangle-neighbour-exceeds-its-certificate`,
  closed with this unit).

What it leaves, each on its own row: the mesh still places a singular
vertex's chart point (`a-singular-vertexs-chart-point-is-moved-by-the-mesh`,
parked on the answer to PR 8697); `one-element-grid-axes-drop-schedule`
stays open on the chart lane's member; the walk's shape is parsed twice
(`a-walked-faces-shape-is-parsed-twice`); the chart lane costs a doubly
curved face 1.1 to 1.75 times the retired lane's time
(`the-chart-lane-costs-a-doubly-curved-face-more-than-the-retired-lane`);
the doors and classifiers the retirement left with no caller
(`the-iso-rectangle-doors-and-the-walks-classifiers-lost-their-only-caller`);
and the lane's symbols still say `trimmed`
(`the-chart-lanes-symbols-still-say-trimmed`).
