---
id: curved-demo-joins-build
kind: issue
title: The curved demo joins build: klein walls 3 and 4, teapot walls 3 and 4, lily wall 8, each tracked at the stop it reaches today
status: parked
opened: 2026-11-03
priority: P0
cost: C
blocked_on: [a-spline-wall-tangent-to-its-partner-at-a-corner-has-no-listed-section, a-tangent-rims-certificate-refuses-beside-the-node-at-1e-12, point-in-solid-refuses-a-ruled-face-a-spline-bounds, a-trimmed-faces-round-cost-does-not-count-its-images-own-knots, a-trim-pieces-one-way-test-refuses-two-demo-joins-at-1e-6]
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
| **klein wall 3**: the swept loop ∪ the revolved bulb | `demos/tour/src/klein.rs` `wall3_pinned` | at ε 1e-6 and 1e-9 past the join and the descriptions, at the interior-loop guard: `CurvedPairUnsupported { site: InteriorLoopGuard, face: 4v1 Cylinder, other_face: 3v3 Nurbs }`, the whole section of the neck's cylinder and a spline wall whose side touches it past the neck's end, `sectarms/a-spline-wall-tangent-to-its-partner-at-a-corner-has-no-listed-section`; at 1e-12 describing a quarter of the neck's inner rim, `EdgeUndescribed { edge: 59v3, TubeNotOneArc }`, `sectarms/a-tangent-rims-certificate-refuses-beside-the-node-at-1e-12` (measured 2026-12-23 on `sectarms/nurbs-cone-arm-3`). Its stop before, that edge's straddling transversality tube at every ε, is taken by that branch's node end on a chart's corner | not known |
| **klein wall 4**: bulb ∖ loop, the self-intersection cut | `demos/tour/src/klein.rs` `wall4_pinned` | past the join and the descriptions, sorting the result's pieces: `Pieces(Probe { shell: 5v1, PartialConeFace { face: 22v3 } })` at ε 1e-6 and 1e-9, `inside/point-in-solid-refuses-a-ruled-face-a-spline-bounds`; at 1e-12 it is built and its volume refuses on face 6v3, past the trimmed lane's span limit, `a-trimmed-faces-round-cost-does-not-count-its-images-own-knots` (measured 2026-12-22 on `sectarms/nurbs-cone-arm`, PR 9817). Its stop before was wall 3's cone × spline germ frame | not known |
| **teapot wall 3**: lofted spout ∪ vessel | `demos/tour/src/teapot.rs` `wall3_probe`, which asserts that it builds at every ε | at ε 1e-9 and 1e-12 it BUILDS and meshes closed (measured 2026-12-22 on main `cef6ddf28e`). At 1e-6 it refuses at its result's volume and the probe is red: `ResultInvalid { NotFinished { [VolumeUncomputable { Face { 22v1, Escalated { props_trim_piece_monotone, margin 4.77e-6 } } }] } }`, `quad/a-trim-pieces-one-way-test-refuses-two-demo-joins-at-1e-6`, red since PR 7537 made the trim images cubic | none known |
| **teapot wall 4**: the whole teapot, vessel ∪ spout ∪ handle in ONE `Node::Union`, spelled spout first | `demos/tour/src/teapot.rs` `wall_probes` (`build_doc`'s `joined`), which asserts that it builds at every ε | wall 3's, at every ε: it builds and meshes closed at 1e-9 and 1e-12 and refuses at 1e-6 with wall 3's finding, face and margin (measured 2026-12-22 on main `cef6ddf28e`) | none known |
| **lily wall 8**: the lofted leaf grown out of the stem's tube | `demos/tour/src/lily.rs` `wall_probes` | measured 2026-12-22 on main `cef6ddf28e`. At ε 1e-9 it BUILDS, and the probe (`lily::wall8_measures`) holds the union's volume, 0.0579238 ± 1.7e-6 m³, to its mesh's at δ 3e-4. At 1e-6 the union BUILDS and meshes closed, and its volume refuses at every resolution asked, `Face { 3v3, Escalated { props_trim_piece_monotone, margin 3.38e-6 } }`, `quad/a-trim-pieces-one-way-test-refuses-two-demo-joins-at-1e-6`; its stop before, the minted section edge's straddling chart tube (`ssiedge/the-chart-tube-never-narrows-a-window-below-its-pcurve-span`), is taken by PR 7537's one image function. At 1e-12 the union is built and its result gate stops at the volume: a leaf wall's face lies under a `General` trim image of more knot spans than the trimmed lane measures a face under, `ResultInvalid { NotFinished { [VolumeUncomputable { Face { 3v3, QuadratureUnsupported { "a General trim image of more knot spans than the trimmed lane measures a face under (1024) …" } } }] } }` (`TRIM_IMAGE_SPANS`), `sectarms/a-trimmed-faces-round-cost-does-not-count-its-images-own-knots` | at 1e-12, nothing past the span limit: with it raised in a probe the union builds and measures 0.0579238 ± 1.7e-6 m³. At 1e-6, not measured past the trim-piece test |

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
  - NURBS × cone, the partner left of
    `sectarms/a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm`
    (X, staged). The cylinder, sphere and torus partners are read
    through the section value (`pair_section::spline_implicit`), which
    is what the join reads; `route`'s own door onto them is not built;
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

**2026-12-22, every join re-measured on main `cef6ddf28e` (`sectarms/demo-joins-remeasure`).** Each ran alone at ε 1e-6, 1e-9 and 1e-12, `ci-tour` profile, three at a time on four cores, times the whole run's with its operands (the teapot's three walls are one evaluation):

| join | 1e-6 | 1e-9 | 1e-12 |
|---|---|---|---|
| klein wall 3 | cone × spline germ frame, 66 s | the same, 74 s | the same, 157 s |
| klein wall 4 | the same, 69 s | the same, 82 s | the same, 152 s |
| teapot wall 2 | builds, meshes | builds, meshes | builds, meshes |
| teapot walls 3 and 4 | the result's volume, trim-piece test (112 s) | build, mesh (254 s) | build, mesh (655 s) |
| lily wall 8 | builds, meshes; its volume refuses, trim-piece test (97 s) | builds, measures, meshes (184 s) | the result's volume, span limit (167 s) |

Teapot wall 2 (the handle's torus ∪ the vessel) builds, validates and meshes at every ε, so its table row is deleted, as this page's rule says; `teapot::wall_probes` holds it. Teapot walls 3 and 4 had been marked retired at every ε and are not at 1e-6, so their rows stand again. The chart-tube row leaves `blocked_on` and the trim-piece row joins it. Three stops are left: the cone partner of the NURBS × implicit arm, the trim-piece test, and the trimmed lane's span limit.
