---
id: curved-demo-joins-build
kind: issue
title: The curved demo joins build: klein walls 3 and 4, teapot walls 2, 3 and 4, lily wall 8, each tracked at the stop it reaches today
status: parked
opened: 2026-11-03
priority: P0
cost: C
blocked_on: [a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung, a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm, the-chart-tube-never-narrows-a-window-below-its-pcurve-span]
---


**What "curved booleans work" means, measured.** The tour's curved demo
joins are booleans a person authors on everyday curved parts: a swept
loop joined to a revolved bulb, a handle and a spout joined to a pot, a
flower welded onto a stem. Each is attempted on every tour run and
pinned by its typed refusal (`demos/tour/src/walls.rs`: a wall whose
refusal changes panics, so the pin cannot rot). This row keeps, in one
place, the stop each join reaches today and the rows known to stand
behind it. Its `blocked_on` is the set of current stops, so lint warns
when one closes. That warning is the cue to re-measure the join and
update the row. The same set is in code: each join's probe is
`walls::join_wall`, which names its stop rows in
`walls::CURVED_JOIN_STOPS` (`demos/tour/src/walls.rs`), and
the tour suite's `walls::the_umbrella_waits_on_every_join_stop`
(`demos/tour/tests/walls.rs`) fails unless this
row's `blocked_on` is exactly the union of those rows. A probe re-pinned
onto a new stop therefore moves this row too, and lint's band rule then
holds the new stop to this row's P0.

Filed 2026-11-03, asked for in chat: the joins' rows were spread over SECT,
SECTARMS, SPLICE, LATHE and SPIRICARM, and the stops of three joins sat
at P1 or P2 under a P0 frontier (`work/README.md`, Priority: a blocker
inherits the band of what waits on it). Those rows were re-banded P0 in
the same change.

## The joins

| join | pin | stops today at | then, as far as is known |
|---|---|---|---|
| **klein wall 3**: the swept loop ∪ the revolved bulb | `demos/tour/src/klein.rs` `wall3_pinned` | `GermFrameUnsupported { a_face: 6v1 Cone, b_face: 3v3 Nurbs }` at ε 1e-9 (measured 2026-12-02 on `splice/stretch-reading`, PR 8039, under `ci-tour`), `sectarms/a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm`. Its stop before, `CurvedPierceEscalated { operand: B, face: 4v1 Cylinder, edge: 10v1, Crossing(OnEdge) }` (the loop's seam ending exactly on the neck cylinder's edge, read 3.1e-9 in band, `splice/a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band`), is taken by PR 8039: the boundary pass carries the end meeting's stretch, and the seam's run along the neck is that end's (C5's stretch rule, PR 7887). Its stop before that, `GermFrameUnsupported { a_face: 6v1 Cone, b_face: 4v1 Nurbs }`, is no longer reached | the NURBS × cone section, `sectarms/a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm`, as far as is known |
| **klein wall 4**: bulb ∖ loop, the self-intersection cut | `demos/tour/src/klein.rs` `wall4_pinned` | wall 3's stop, the same refusal and payload as wall 3's union (`wall4_pinned` compares them): `GermFrameUnsupported { a_face: 6v1 Cone, b_face: 3v3 Nurbs }` since PR 8039 | everything wall 3 meets, under ∖ |
| **teapot wall 2**: handle (torus) ∪ vessel (sphere), drawn | `demos/tour/src/teapot.rs` `wall_probes` | RETIRED 2026-12-02 (`tesslane/projected-spline-trims`): the union builds, validates and MESHES; `wall_probes` asserts on every pass that its mesh at the scene's δ 2e-4 exists, is closed and is wound (measured once more, on a probe that did not ship, at δ 2e-2, 5e-3 and 1e-3 at ε 1e-9), and its `walls::CURVED_JOIN_STOPS` entry is gone. Measured again 2026-12-06 (`splice/teapot-joined-pot`): the joined pot meshes closed and wound at ε 1e-6 and 1e-12 as well. The handle ∪ vessel union builds at 1e-12 too, where the montage still draws the four parts apart because the spout's join stops there. At ε 1e-6 and 1e-9 the montage draws the pot joined with the handle and the spout in one `Node::Union[vessel, spout, handle]` (`teapot::build_doc`'s `joined`), held on every pass by `teapot::wall_probes` | none |
| **teapot wall 3**: lofted spout ∪ vessel | `demos/tour/src/teapot.rs` `wall3_probe` | the union BUILDS and validates at ε 1e-6 and 1e-9 (measured 2026-11-29 on `quad/rational-trimmed-arm`): the section loop decides, the inside/outside test crosses the spout's spline walls, and the result's volume is measured, the spout's cut walls (rational charts of bidegree (2, 3), weights constant along the loft, each trimmed by a `General` row) taking the trimmed lane's rational arm, every one accepted at its round 0. There the joined pot MESHES, closed and wound at δ 2e-4 (measured 2026-12-04 on `tesslane/projected-spline-trims` at ε 1e-9, both member orders, on a tree holding main at `080fefddfe`): the section edge's projected spline image on the belly's sphere is chorded from its speed bound, read span by span; `teapot::wall3_probe` asserts the mesh where it pinned the refusal. The montage draws the whole teapot joined at those ε, in one `Node::Union[vessel, spout, handle]` held on every pass by `teapot::wall_probes`. At 1e-12 it stops in the join: a chord of the belly's sphere on a spout wall escalates at rest (`Escalated { check: PlaneNurbsHullValue }`, a 1.01e-12 m miss), `sectarms/a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung`. Its stops before, the result's volume (`VolumeUncomputable { Face { QuadratureUnsupported: "a RATIONAL chart reached the trimmed lane …" } }`, `quad/a-rational-spline-face-with-a-general-row-has-no-volume-lane`, 2026-11-27), the section loop undecided (`Join(SectionLoopUndecided)`, 2026-11-26), the NURBS × sphere germ frame (`GermFrameUnsupported { a_face: 6v1 Sphere, b_face: 3v3 Nurbs }`, measured 2026-11-04), the seam split (PR 6441) and the held pierce (PR 6435), are taken | at 1e-12, re-measuring the mesh once the join builds, and drawing the joined teapot there |
| **teapot wall 4**: the whole teapot, vessel ∪ spout ∪ handle in ONE `Node::Union`, spelled spout first | `demos/tour/src/teapot.rs` `build_doc`'s `joined` | RETIRED 2026-12-07 (`splice/keys-only-mint-on-the-spouted-fold`): the fold step adding the handle to the spouted pot refused a keys-only pcurve mint (`PcurveMint { face: FaceKey(18v3), refusal: KeysOnly }`) where the chord join re-homed a ring of the belly face onto the face its first `mef` divided off; the join now re-homes it through the band-taking door (`ring_move_minting`). The scene spells the joined teapot `[vessel, spout, handle]`, and it builds, validates and meshes at ε 1e-6 and 1e-9 (`teapot::wall_probes`), its gallery row unchanged (29 faces, 40 unproven coincidences). The probe and its `walls::CURVED_JOIN_STOPS` entry are gone. At 1e-12 it stops at wall 3's join stop | at 1e-12, wall 3's |
| **lily wall 8**: the lofted leaf grown out of the stem's tube | `demos/tour/src/lily.rs` `wall_probes` | at ε 1e-9 it BUILDS (measured 2026-12-15 on `quad/rational-along-v`): past the pierce pass and the slit, the union's result gate measures the leaf's two lofted walls by the trimmed lane's composite inner rule, and the probe (`lily::wall8_measures`) holds the union's volume to its mesh's at δ 3e-4. Its stop before, the result gate's `QuadratureUnsupported { "a RATIONAL chart whose weights vary along v …" }` (2026-12-11, `quad/a-rational-chart-whose-weights-vary-along-v-has-no-trimmed-lane`), is taken. Its stop before that, `EdgeInFace { gap: SplineFace }` (2026-11-29, `splice/an-unread-rider-related-only-by-its-own-vertices-refuses`), is taken. At 1e-6 it stops in the join instead, on the minted torus × spline section edge's tube, whose span-sized chart windows hold zero at every rung (measured 2026-12-10 on `ssiedge/tube-zero-lower-bound`, PR 8922): `Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: Escalated { check: TransversalityTube, predicate ssi_tube_transversality_straddle } })))`, `ssiedge/the-chart-tube-never-narrows-a-window-below-its-pcurve-span`. At 1e-12 (measured 2026-12-06 on `splice/torus-composite-about-the-core`, the torus composite posed about the tube's core) the torus × spline section marches and the join mints its edge, whose at-rest certificate escalates on the leaf wall's image of the arc: `Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: Escalated { check: PlaneNurbsHullValue, margin 4.96e-12, predicate ssi_hull_value_chart } })))`, `sectarms/a-curved-partners-arc-is-imaged-at-rest-no-finer-than-the-mints-finest-rung`. Its stop before, the march's budget on the fitted carrier's limb 2 against the thin stem torus (`splice/lily-wall-8-at-1e-12-spends-the-stem-sections-march-on-limb-2-against-the-thin-torus`), is taken. Its stop before, `HeldPierceUnbuilt { placed: false }` (2026-11-25, `splice/lily-wall-8s-leaf-wall-lifts-no-closed-trim-at-the-pierce-pass`), is taken | not measured past the tube at 1e-6 or the arc's image at 1e-12 |

Not joins, so not on this row: the tour's other walls are other verbs
(lily 3 and 4, an oblique extrude and a non-uniform scale), meshes
(lily 7, torusvessel 1) or a fillet (klein 2).

"Then" is what the rows' own measurements say comes next, and it has
been wrong before: lily wall 8's stop moved at least five times
between 2026-10-26 and 2026-11-01 (`work/splice/log.md`). Read it as a lower
bound.

## The ground behind them

The joins are witnesses. What they fail on is a few tables of
kind-pair arms, and most of the remaining curved-boolean work is
filling those tables. Read the rows here before estimating how far the
frontier is.

- **C5's section arms** (`crates/geom-brep/src/intersect.rs` `route`).
  Unimplemented today:
  - cone × cone and cone × sphere in general pose,
    `sectcone/cone-sphere-and-cone-cone-in-general-pose-have-no-rung-three-door`
    (cone × torus off the axis has its door since PR 7395);
  - NURBS × cylinder, cone, sphere and torus, which is
    `sectarms/a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm`
    (X, staged) and its torus row;
  - plane × torus off the axis's planes (the general spiric), which is
    `secttorus/c5-plane-torus-cone-cylinder-arms` (X).

  `Approx` is off every roster by decision (`reduce.rs`,
  `boolean_arm_exists`), not by gap.
- **The join frames past a section**: cone against an oblique cylinder
  or cone (`sectarms/cone-germ-pairs-against-a-curved-face-have-no-section-frame`),
  skew cylinders (`sectarms/skew-cylinder-germ-pair-has-no-section-frame`).
- **The ops' rosters**: ∖ and ∩ admit no spline face
  (`splice/a-spline-face-has-no-subtract-or-intersect-lane`).
- **The result gate's volume lanes**: a union that builds is still
  refused when a face's trim has no quadrature. Cylinder and sphere
  faces trimmed by a fitted chord have none, so every cylinder × sphere
  boolean that builds refuses. Torus faces trimmed by a spline rim have
  none either. Both are the two SPIRICARM rows above.
- **The census at the result**:
  `restread/census-cross-solid-curved-pairs-undecidable-on-shell-results`
  (X), with three parked P0 rows behind it (REACHHOLD's door census and
  FLUSH's two).

## Keeping this row true

- A PR that re-pins one of these walls updates the join's row in the
  table above, its entry in `walls::CURVED_JOIN_STOPS`, and
  `blocked_on` if the stop's row changed. The wall probe panics on any
  change of refusal, and its panic names the entry and this row; the
  tour's `the_umbrella_waits_on_every_join_stop` fails when the entry
  and `blocked_on` disagree.
- A PR that retires a wall (the join builds) deletes its table row and
  says so in its body. The row closes when the table is empty.
- A new curved demo join joins the table when its scene pins it, with
  `walls::join_wall` as its probe and an entry in
  `walls::CURVED_JOIN_STOPS`.

Moved from `work/issues/` to `work/splice/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

**2026-12-07, evidence from TESSLANE (klein wall 3's stop has moved on main; the tour panics).** On `tesslane/rectangle-faces` at `6437641af6f`, which is main at `2e4b4e04f8e` plus a diff that reaches no source outside `crates/mesh/src` (the wall is `pncad::topo::union`, upstream of any meshing), klein wall 3 no longer stops at `wall3_pinned`'s `GermFrameUnsupported { 6v1 Cone, 3v3 Nurbs }`. It answers `Escalated { decision: PierceCurvature, diag: Indeterminate { margin: MarginDiag(Invalid), .. }, predicate: Some("bool_pierce_sector_side_curved") }`, and `walls::join_wall` panics "the wall MOVED":
- at ε 1e-9, band (1e-9, 1e-8): the render lane's `demo tour (STL + STEP + UV SVGs + scenes.json)` step, run 47754186407, job 146413735393;
- at ε 1e-12, band (1e-12, 1e-11): `demo-tour eps_regression::tour_runs_green_at_eps_1e_12`, CI run 47754035011, job 146413704523.

The same branch one merge of main earlier (`57dafdda579`, main at `a567e859fd9`) had the demos job green. The merges of main between the two that touch boolean source are PR 8579, PR 8628 and PR 8667; which one moved the wall is not bisected, and none of the three ran the demos job (their diffs do not touch `demos/`). Until the wall's probe and its findings-list entry are re-derived, every render dispatched on a branch carrying main fails at the tour step.

**2026-12-15, lily wall 8 builds at ε 1e-9 (`quad/rational-along-v`).** The face its result gate refused is either of the long leaf's two lofted blade walls, a bidegree (3, 2) NURBS whose `v` is the profile arc (weights `1, w, 1`) and whose `u` is the loft (25 control columns, 22 spans). The skin fit interpolates the arc's middle weight `w` along the loft (0.80–0.95 on one wall, 0.90–0.99 on the other), so the weights vary both ways. The trimmed lane now takes such a chart through a composite inner `v` rule with an `f_vv` remainder, and the union builds; `lily::wall8_measures` holds its volume to its mesh's. The row `quad/a-rational-chart-whose-weights-vary-along-v-has-no-trimmed-lane` is closed and leaves `blocked_on` and `walls::CURVED_JOIN_STOPS`. Wall 8 still stops in the join at 1e-12 (the arc's image) and, where it is reached, at 1e-6 (the tube), so its table row stays. This row's status is unchanged.
