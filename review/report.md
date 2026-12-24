# Review: PR 10328 at `a13b0fc0f2`

Base `3310c470c4`. Branch `ovoid/review-spheroid-p5`.

## Verdict: APPROVE-WITH-FIXES

3 MAJOR, 8 MINOR, 5 NOTE. The numbers (chart, inverse, residual, bounds) held everywhere they were
tried. What did not hold: tier 3 panics on a spheroid band, one of its checks goes silent on a spheroid, and
several refusals tell the reader something false about a valid one. No door outside tests mints a spheroid, so none
of this reaches a user yet, and all of it should be fixed before one does.

"DEMONSTRATED" means run here. "BY-INSPECTION" means only read. The body driven is the lower unit
half ball of `sphere_cap(0.0)` with its curved face's surface replaced by
`Spheroid { a: 1, c: 0.5 }`, then `c: 3`. Its rim lies on all three
(`crates/topo/src/review_p5_drive.rs`).

## MAJOR

**M1. `validate_geometric` panics on a spheroid face with two loops.** DEMONSTRATED.
`crates/topo/src/one_region.rs:218`, let in by the arm the PR adds at `:78`. Input: `seamless_cone_band(1, 2)`
with its wall's surface replaced by the spheroid through both rims (`a_face_of_two_loops` in the probe
file), at a/c = 2 and 0.5. `validate` passes the body. `validate_geometric` then panics: "internal error: entered
unreachable code: the curved doors answer no Curved(KindUnsupported { kind: Spheroid })". The same band on a
sphere (a/c = 1) does not panic. The PR lists the kind among those whose cycles this arm reads, and makes the
containment door refuse it with `KindUnsupported` (`crates/topo/src/contain.rs:1181`), but `door_side` maps three
refusals and calls the rest unreachable. The two edits contradict each other. A band between two parallels is an
ordinary face of a revolve, so the next step reaches this. The PR body does not mention it.

**M2. Tier 3 says nothing of a pole inside a spheroid face.** DEMONSTRATED, mechanism by reading.
`crates/topo/src/validate.rs:9659`. On the sphere half ball `validate_geometric` reports "a pole of a sphere lies
inside a face on that surface rather than at one of its corners". On the spheroid half balls, whose pole is just as
interior, there is no finding about the pole, not even an undecided one. The face's loops are kept for that check by
`matches!(surface, Surface::Sphere { .. } | Surface::Cone { .. })`, so a spheroid's are never kept and the check
never runs. This is a silent site of the shape the census is about, and the PR does not list it. The call still
refuses the body today through its edges (M3.2), which masks it. Adding the kind to that `matches!` alone would
reach M1's panic: `door_side` asked at the pole panics too.

**M3. Refusals that misdescribe a valid spheroid.** DEMONSTRATED except item 6. The PR body says each
refusal is the kind's own and "not built yet". One class:

1. Mass properties and shell classification: "no closed form here measures a NURBS or Approx carrier.
   Recourse: state the face on an analytic surface, where one is". Wrong kind, and a recourse that is already
   met. `crates/geom-brep/src/props/curved.rs:467, 676, 1211, 2548, 2682`; text at
   `crates/geom-brep/src/props/mod.rs:959-962`.
2. Every edge on a spheroid. The poison curvature arm reaches the edge certificate, which reports an
   undecided reading: "Recourse: move the geometry so that edge's faces clearly run farther ...; an
   unreadable margin may indicate a kernel or file defect worth reporting". `mev` of a spheroid and plane section
   gives "margin is invalid"; the same edge on the sphere certifies. A spline is refused by type before it gets
   here, and a spheroid passes because `is_analytic` is true of it
   (`crates/geom-brep/src/curvature_arm.rs:199`).
3. `point_in_solid` at z = -0.75, -2, -30 (oblate) and -3.5, -30 (prolate): "a test ray from the point met
   none of its boundary ... Recourse: test a point whose rays meet the boundary". The kind is not named and
   no point helps. Other points do name the kind. `crates/topo/src/solid_contain.rs`.
4. The pcurve refusal: "every analytic chart certifies its closed-form (Harmonic) classes", false of the chart
   it is refusing (`PcurveCertifyError::UnsupportedChart`).
5. `offset_charts_together` and `replace_face_offset` are right, and are the wording the others lack.
6. BY-INSPECTION: STEP export says "every elementary surface prints ... what refuses is an approximating
   surface" (`crates/step-export/src/lib.rs:346-353`, raised at `writer.rs:881`).

## MINOR

- **m1. Unsafe-direction bounds are pinned only at equal radii.** DEMONSTRATED by mutant. Each of these stays
  green on every row that builds a spheroid: `chart_stretch_sup` answering `c` in place of `max(a, c)`
  (`crates/geom-brep/src/pcurve_cache.rs:10739`; ten times short at 10:1), and `frame_defect` with `a` and
  `c` exchanged (`:8873`).
- **m2. Census fixes with no row.** DEMONSTRATED by mutant. `pcurves_rings` `arms` put back on the upper
  bound (`crates/topo/src/pcurves_rings.rs:899`), which is one of the six silent sites the body lists.
  `singular_ends` answering "no poles" (`crates/topo/src/injective.rs:7537`), another of the six.
  `translated_surface` answering `None` (`topo/src/props/quad_lane.rs:292`), a third.
- **m3. A spheroid can drop out of the pcurve pass unnoticed.** DEMONSTRATED by mutant. With `chart_mints`
  answering `false` (`crates/topo/src/pcurves/mint.rs:413`), `validate_pcurves` on the driven body goes from
  two findings to none, and no row reddens.
- **m4. `shares_content_by` can forget the polar radius** (`crates/geom/src/surfaces.rs:422`) with no row red.
  DEMONSTRATED by mutant. Two different spheroids would then be one surface.
- **m5. The centre is not poison at `f64`.** DEMONSTRATED. `implicit_residual` there is `-inf`, `is_poison` is
  false, and the band decides `Negative`. At `Interval` it is poison and escalates. The module doc
  (`crates/geom-brep/src/implicit.rs:46-47`) and the PR body say both are poison.
- **m6. "Within a factor `1 ± κδ`" is false inside once κδ is large.** DEMONSTRATED at a = c = 1.5, κδ = 0.9: off by
  a factor of 4.5, not 0.9. On a sphere the inside error is κδ/(2(1 - κδ)), above κδ from κδ = 1/2
  (`implicit.rs:55`). True in the band, where it is used.
- **m7. New refusals that no row reaches.** BY-INSPECTION, except that mutating the mesh route's arm left every row green.
  Mesh `UnsupportedSurface` (`crates/mesh/src/chart_table.rs:241`, `tessellate.rs:275`) is only constructed
  for its text. `WallBendError::Unread` (`crates/geom-brep/src/enters.rs:873`) has no row, and its one consumer is
  `unreachable!` (`crates/topo/src/splitting/rules.rs:304-309`). My probe reaches it directly.
- **m8. `offset_axial::surface_residual` answers zero, "on the surface", for a spheroid**
  (`crates/topo/src/offset_axial.rs:3920`). BY-INSPECTION; unreachable, since `classify` refuses first
  (that refusal is DEMONSTRATED). The spindle arm beside it answers poison and says why.

## NOTE

- **n1.** The PR body calls two tracker rows open that are closed. The one-band row was closed by PR 10312,
  which is in the base. The withdrawn-offer row it cites was closed as a duplicate; the open one is
  `main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency`.
- **n2.** `singularity_noun` (`crates/topo/src/validate.rs:5303`) would call a spheroid's pole "a pole of a sphere".
- **n3.** Other mutants with nothing red: `run_harmonic_checks`' guard dropped, `lane_of` giving a lane, the
  singular-walk `Shape` read as a sphere, `bends_into_material` skipping its refusal, `composite::chart`'s
  guard dropped, `v_lever` answering 1, `chart_region`'s arm given a value, `transform` mapping a reflected
  axis with the wrong sense, `simply_connected_kind` answering no, `axis_distance` answering `a`. Some may be
  caught by a second guard; I did not separate those. The reflection one does change the driven answer.
- **n4.** Off the surface the residual near the centre grows like -a²/(2ρ), so a size there says nothing of clearance.
  I found no reader that takes it so.
- **n5.** The body's check table still lists rows as running or queued. I did not run those jobs.

## The claims

| # | outcome | what was run |
|---|---|---|
| 1 no silent answer | **broken** (M2), and M1 is a panic | about 45 doors driven at three shapes; the rest of the census read |
| 2 facts kept by the stretch | held | transform, mirror, reversal and pole readings driven; rest read |
| 3 bounds true | held for `chart_stretch_sup`, `azimuth_lever`, its `_inf`, `frame_defect` | eight radius pairs to 1000:1, 820 windows each, poles included, some at `Interval`. `polar_arm` and its `_inf` checked only against the speed's range; `Placement` read |
| 4 chart, inverse, normal agree | held at `f64` | 11,907 points, radii 1e-6 to 1e6, aspects to 1000:1. Other scalars: only the PR's row |
| 5 residual | held as four bounds; two doc errors (m5, m6) | true distance by my own scan and golden section |
| 6 inverse off the surface | factor held | measured 5.05000 at 10:1, 500.0005 at 1000:1. "Not reached" readers read, not driven |
| 7 witness | held | by reading; driven only through transforms |
| 8 equal radii | held | (1.5, 1.5) through every numeric probe; no reader divides by a - c |
| 9 no other kind moves | **not settled** | no difference seen, but the before and after comparison was not made (see below) |
| 10 refusals right | **broken** (M1, M3, m7) | driven |
| 11 rows can go red | **broken in part** (m1 to m4) | 32 mutants, one at a time |
| 12 failures are main's | one held, two no longer fail | see below |

**Claim 12.** On `3310c470c4`, `every_withdrawn_tolerance_stays_withdrawn` fails with the recorded text, and it
fails the same at the head. The two one-band rows **pass** at 1e-6 on both. They were failures of
an older main, so there is nothing left to excuse.

**Claim 11.** Red as they should be: the cover's polar half-height, the framed jet, the `Placement` lever,
`azimuth_lever_inf`, the poles' distance, a curvature value, `periodic`, `on_canonical_sheet`,
`chart_regular`, `iso_is_circle`, `by_kind`, `window_of`, `incidence_chart`, `polar_arm_inf`. The set run
was the rows that name the kind or a kind table, plus the four integration rows on a spheroid, and not the
whole suites. A mutant acts on a spheroid only, so a row that never builds one cannot see it. The other
packages' three rows that name the kind (mesh, step-export, sweep integration) were not run.

## Deviations

Reported and sound: equal radii allowed; `v_lever` an `Option`. Unreported: M1; M2; M3's texts; m8, which the body
does not mention beside `classify`.

## Rubric

- Idiom and structure: 3. Two of the edits contradict each other (M1). Otherwise: One arm in the existing chart enum, one witness, bounds in the existing helpers.
- Test quality: 3. The geometry rows are strong; bounds and several census fixes are pinned at equal radii or not at all.
- Honesty of docs: 3. Careful on the whole, with "both are poison", `1 ± κδ`, closed rows called open, and refusals the body calls the kind's own.
- Refusal quality: 2. The offset doors are right, and most others borrow another kind's text.
- Risk to other kinds: 4. Read as unchanged; not compared by a full run.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only as context. The ones that matter most are marked (*).

1. (*) Q4, sure. `crates/geom-brep/src/edge_nurbs.rs` `is_analytic`. It used to imply "has a closed-form lane" and no
   longer does. Two callers patch it by hand (`pcurve_cache.rs:8344`, `lane_of` at
   `pcurve_cache/projected.rs:2499`), and the edge certificate does not, which is M3.2. The class is every
   caller that reads "analytic" as "readable".
2. (*) Q4, sure. `crates/topo/src/one_region.rs:218`. The `unreachable!` rests on every kind that the function's
   callers list having a door, which was true until this PR (M1). `crates/topo/src/validate.rs:9659` rests on spheres and
   cones being the only non-spindle kinds with singular points, which was also true until now (M2). The class is every
   place that states a premise about "the curved kinds" without a match that the compiler checks.
3. (*) Q3, sure. `crates/geom-brep/src/pcurve_cache/placement_rows.rs:1179`. The row for `frame_defect` compares a round
   spheroid with a sphere, so exchanging the radii passes. The row for `chart_stretch_sup`
   (`implicit.rs:1773`) has the same shape.
4. Q3, sure. `crates/mesh/src/chart_table.rs:759` `a_spheroid_has_no_analytic_row`. Its doc says the face's row refuses its kind.
   It asserts `MissingEntity` from the inner constructor, and nothing asserts the kind's refusal.
5. Q1, likely. The kind's refusal is told five ways: `MissingEntity`, `UnsupportedSurface`, `Unimplemented`,
   `KindUnsupported`, a carrier phrase. The offset door's wording is the clear one.
6. Q1, likely. "which no clearance reading takes yet" (`topo/src/clearance.rs:6431`) and "which no reading
   takes yet" (`topo/src/injective.rs:2233`) are near copies of one sentence.
7. Q1, unsure. The `Display` of `SpheroidMiss` and `NotASpheroid` (`crates/geom/src/surfaces/spheroid.rs:105-131`) looks
   like another copy of the ring's and sheet's.
8. Q2, sure. `crates/geom-brep/src/pcurve_cache.rs:13153` and `pcurve_cache/line_incidence.rs:101` rest on a comment that
   `incidence_chart` was asked first. No type says so. `topo/src/injective.rs:5911` does the same with `window_of`.
9. Q2, likely. `crates/topo/src/pcurves/mint.rs:1928` (`polar_arm_inf`, `_ => polar_arm(surface)`) and
   `pcurve_cache.rs:15676` (`incidence_chart`, `_ => Ok(())`) are new wildcard arms of the shape the census warns
   about. The next kind would inherit an upper bound as a lower one.
10. Q5, sure. `implicit.rs:47` and `:55`, as m5 and m6.
11. Q5, likely. `crates/topo/src/offset_axial.rs:3920`. The spindle arm's comment says a zero would certify an unmeasured
    edge, and the wildcard below returns that zero for a spheroid.
12. Q6, likely. `crates/viewer/src/placement.rs:1552-1555` leaves the spheroid out by an equality and a filter. The
    comment links its row, so it is scheduled, but nothing fails when the row closes.
13. Q7, likely. I would have given "this chart has a lane" its own predicate and let the certificate ask it before
    any curvature arm.
14. Q5, sure. Lines run past the file's wrap after a phrase was added: `crates/topo/src/chart.rs:152, 201`,
    `crates/geom/src/surfaces.rs` `angle_periods`' doc, `topo/src/merge_faces.rs:82-84`.
15. Q1, unsure. `sphere_poles(axis, polar)` in `chart_singularity.rs:339` serves both kinds under the
    sphere's name.

## What was run, and what was not

Run: the three probe suites; 32 mutants (`review/mutants.patch`, armed by `P5_MUT`); the offset door; the two
1e-6 rows and the slow row on base and head; geom's whole lib suite with my edits in and no mutant armed (green).
With a time limit, and cut short with no failure printed: geom-brep's lib and integration suites and topo's lib suite.
In topo's integration suite, the "sphere" rows gave one failure, on
`a_turned_half_cap_at_a_tight_k_keeps_its_twin`. That row asks for its own process, and it passes alone on both
trees. The "cone" rows passed, and the "ring" rows were cut short.

A first pass of the topo mutants from 24 on used the base's binary, because the two trees share a
file name in one target folder. I noticed by the test count and ran them again. The results above are the second pass.

Not run, and the review was closed at the orchestrator's request with these open: any comparison of
answers on a corpus between base and head (claim 9); my own chart checks at `Dual` and `Sym`; the mesh and
STEP doors on a spheroid body; clippy, Python, wasm, the viewer and the tools. The search of TypeScript,
Python and docs for kind lists was partial. I read no other review branch and no new PR comment.
