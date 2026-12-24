# Review of PR 10328: a spheroid is a surface kind

Frozen head `a13b0fc0f2`, merge base `3310c470c4`. Paths are at the frozen head.

## Verdict

**NOT-MERGEABLE-AS-IS.** 2 MAJOR, 8 MINOR, 5 NOTE.

The chart, inverse, normal, jet, residual and lever bounds are right at every shape I tried. What fails is the census: one site panics, and one passes a spheroid over without a word.

## Findings

### MAJOR

**M1. Tier 3 and the finish panic on a spheroid face with two boundary cycles.** DEMONSTRATED.
`crates/topo/src/one_region.rs:78` (added here) lets a spheroid into `region_errors`; `crates/topo/src/contain.rs:1181` (added here) answers `PointInSolidError::KindUnsupported`; `crates/topo/src/one_region.rs:218`, `door_side`, holds that answer to be unreachable.
Input: `sweep::test_support::dome(1.0)`, its sphere restated as a spheroid with radii `(1, 1)`, so point for point the same body. The sphere's body passes. The spheroid's gives:
`internal error: entered unreachable code: the curved doors answer no Curved(KindUnsupported { face: FaceKey(5v1), kind: Spheroid })`.
The lantern and the full sphere zone panic the same way, at polar radius 1 and 1.5 times. `topo::finish` panics too, and it is the door that any later mint goes through. The next unit's first zone or cap with a bore meets this.
Row: `v1_the_finish_refuses_a_spheroid_zone_typed` (`crates/sweep/tests/review_spheroid_v1.rs`), red on the frozen head.

**M2. Tier 3 drops a spheroid's poles in silence, and the PR's census does not have the site.** DEMONSTRATED.
`crates/topo/src/validate.rs:9659`: `if matches!(surface, Surface::Sphere { .. } | Surface::Cone { .. }) { flattened.insert(..) }`. Only a face in `flattened` is asked whether its chart's singular points are vertices. `singular_points` lists a spheroid's poles, and this never asks for them.
Input: the lens of two unit balls 1.4 apart, one face's sense flipped, so that the face holds both poles. As spheres: `CurvedSenseInverted` and two `ChartSingularityNotAVertex`. As spheroids of equal radii: none of the three, and no finding that says the poles were not read.
Today the body is refused all the same, by its pcurves and its edges, so no wrong body passes. That cover goes when the pcurve lane is built, and nothing then points here. I call it MAJOR because the PR's claim is that no such site is left. Adding the kind to the `matches!` alone leads to M1's panic through `door_side`.

### MINOR

**m1. A healthy crease on a spheroid is refused as a sliver, with advice to move the geometry.** DEMONSTRATED.
`crates/geom-brep/src/implicit.rs:465` makes the curvature poison. The hemisphere, half zone and lens with equal radii then give `SliverDihedral { check: Arm, margin: Invalid }` and `EdgeCertification { Escalated { TransversalityArm } }`: "whether an edge is between faces wide enough, for how they curve, to measure their angle is undecided. Recourse: move the geometry so that edge's faces clearly run farther ...; an unreadable margin may indicate a kernel or file defect". The sphere's body passes. The kind is not named, "not built yet" is not said, and the advice cannot help. The body's census has curvature as "refused".

**m2. Mass properties call a spheroid a NURBS.** DEMONSTRATED.
`crates/geom-brep/src/props/curved.rs:467`, `:676`, `:1211`, `:2548`, `:2682` answer `PropsError::Unimplemented`, whose words (`props/mod.rs:960`) are "no closed form here measures a NURBS or Approx carrier. Recourse: state the face on an analytic surface, where one is". A spheroid is an analytic surface. The full, structural and classifying measures all say it.

**m3. A point whose ray misses the spheroid is refused without naming it.** DEMONSTRATED.
`point_in_solid` at `(5, 0.1, 0.2)` against the restated ball says that "a test ray from the point met none of its boundary, and neither its volume, whose sign could not be certified ..." and to "test a point whose rays meet the boundary". Points nearer do name the kind.

**m4. The residual reads far-off points as on the surface once `κε` is not small, and nothing guards that.** DEMONSTRATED.
`implicit.rs:55` and the body say a decision against the band is "right to first order" and "No reader needed a new guard". The factor is `1 ± κδ` with `κ = max/min²`, and the witness bounds each radius by the band, not `κ`. At ε = 1e-9, the farthest point outside that the band decides Zero:

| a, c (m) | κε | stands off |
|---|---|---|
| 1, 1e-4 | 0.1 | 1.0 ε |
| 1, 3e-5 | 1.1 | 1.2 ε |
| 1, 1e-5 | 10 | 4.7 ε |
| 1, 1e-6 | 1e3 | 452 ε |
| 1, 2e-8 | 2.5e6 | 8.7e5 ε, or 0.87 mm |

About `κε/2`. A sphere cannot reach this, since there `κε < 0.1`. At ε = 1e-6 a 1 m disc under about 0.7 mm thick is in it, by the same formula and not run. The bound itself holds; its premise is not stated where it is used. No reader that would act on it is reached today.

**m5. The chart's twin is known on a sphere alone.** BY-INSPECTION.
`S(u + π, π − v) = S(u, v)` holds on a spheroid term for term. `crates/topo/src/pcurves/mint.rs:1990` (`sphere_twin`) gives `None`, read as "no second candidate"; `crates/geom-brep/src/pcurve_cache.rs:9652` and `pcurve_cache/projected.rs:4940` do the same, the last saying "only the sphere's twin is". A walk across a pole would read as discontinuous. The pcurve refusal stands in front today. The body does not list these.

**m6. Five of my fifteen mutants live, four of them at three sites that the body lists as silently wrong.** DEMONSTRATED, within the rows named under "What I executed".
`injective::singular_ends` answering no poles, and answering poles at the equatorial radius; `quad_lane::translated_surface` answering `None`; `Chart::v_lever` answering `Some(1)`. The fifth is `closed_surface` answering "not closed". Each fix can be undone with those rows green.

**m7. The body's account of the red rows on main is stale.** DEMONSTRATED.
It says that the two ε = 1e-6 rows, red on `ceb544775`, match an open row on main. The row was open there. It is closed at the frozen head (`work/green/main-red-two-one-band-cover-rows-hold-a-flat-slack-at-1e-6.md`), by `c8c453682f`, which is in `3310c470c4`, and both rows pass at 1e-6 on `3310c470c4` and on the frozen head. So the reproduction that the body has queued cannot succeed. The slow row does fail on `3310c470c4`, with the same message as here, but the file that the body cites for it is closed; the open one is `main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency.md`.

**m8. `TessellateError::UnsupportedSurface` is reached by no test.** BY-INSPECTION.
`crates/mesh/src/chart_table.rs`, `a_spheroid_has_no_analytic_row`, says "the face's row refuses its kind, and the row constructor refuses it too" and asserts only the constructor, which answers `MissingEntity`. `errors.rs` builds the variant by hand.

### NOTE

- **n1.** `crates/topo/src/boolean/slit.rs`, `conic_or_line_on`: a spheroid falls to the arm for splines, whose words are "the face is a spline". The new row there asserts `Placed::Unread(_)` and so does not see the name. BY-INSPECTION.
- **n2.** `overlap` of a spheroid face with itself says "face 2v1 does not resolve", for a face that does. The sphere's gives `true`. DEMONSTRATED.
- **n3.** `props.rs:7283`, `reads_rings`: a spheroid falls to `_ => false`, whose refusal advises moving the cut. Not reached: `Unimplemented` came first on the bodies I drove. BY-INSPECTION.
- **n4.** `validate.rs:9649` takes only a sphere's face with no area-bounding loop as the whole surface. BY-INSPECTION.
- **n5.** No row in the PR is past 10:1, or away from sizes near 1 m. Mine are, and hold.

## Each claim

| # | verdict | what I ran |
|---|---|---|
| 1 | **broken** | M1, M2, m5. Eight bodies, every sphere restated, through tiers 1 to 3; three of them through 16 other doors |
| 2 | held, but for the twin (m5) | chart, seam, poles and period by sampling; transform and mirror on bodies; the rest read |
| 3 | held | 16 shapes to 1000:1 both ways, radii 1e-6 to 1e6, 400 windows each, many on a pole, `f64` and `Interval`: `chart_stretch_sup`, `Placement`, `azimuth_lever_inf`. `frame_defect`'s axis share on 4,000 frames each. `polar_arm` and `polar_arm_inf` read, beside the PR's row |
| 4 | held | 4,000 points a shape at `f64` for inverse, normal, all five derivatives, seam and poles; residual and inverse at 60 points a shape at `Interval`, `Dual` and `Sym` of each (the `Interval` duals and the `Sym`s with a frame of whole numbers only). The inverse's rounding grows as `a/c` (1.2e-13 of the size at 1000:1) |
| 5 | bounds held; **the use of the first one broken past `κε ≈ 1`** (m4) | 60,000 points a shape against my own ellipse distance (bisection), with 20,000 near ones. Sign right everywhere but the centre, which reads `-inf` at `f64`. No reader that takes the size as a clearance was reached; that part is read |
| 6 | held | the factor is attained and not passed: 5.0500 at 10:1, 500.0005 at 1000:1. The "not reached" rows were read |
| 7 | held as far as run | radii kept by translation and mirror. Reversal, lifts and the private fields read. I found no scaling map of a body |
| 8 | held | a − c from 0 to 1e-5 of the size, both signs, 500 points each, at three sizes |
| 9 | held on what I compared | 396 answers on 11 bodies, on `3310c470c4` and on the frozen head, equal to the last digit: tier 3, mass, pcurve mint, cover, pose, overlap, offset, chart, residual, gradient, curvature, wedges, containment; and, finished, union, difference and intersection with a ball, shell, mesh and STEP text. Bodies made only by `sweep`'s fixtures, default ε only |
| 10 | **broken** | m1, m2, m3; n1, n2 |
| 11 | **partly broken** | 15 mutants, 10 red, 5 alive (m6) |
| 12 | **does not hold at this head for two rows, holds for one** | m7 |

## Spec deviations

Reported by the body: seven, and I have nothing against them. Not reported: curvature is refused by poison, which readers pass on as an undecided margin (m1). The body says that an existing refusal takes the kind at most sites, but not that some of those refusals name another kind (m2, n1).

## Rubric

- **Idiom and structure: 4.** One more arm of `ChartArm`, a witness in the house form, wildcards turned into full matches; but `max(a, c)` is written three times.
- **Test quality: 3.** The equator as carrier is a good device, since only a refusal of the kind can pass. No row puts a spheroid body through tier 3, which finds M1 at once.
- **Honesty of docs and comments: 4.** The body says what its sweep could not match and what did not run. "Each would have answered wrongly" reads as a full list and is not one, and m7 is stale.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in the files that I name. The ones that matter most are marked **\***.

- **\* Two lists of what the region doors take, kept by hand** (`one_region.rs:78`, `contain.rs:1181`, `one_region.rs:218`; Q1, Q4, sure). One list admits a kind, another refuses it, and an `unreachable!` holds that they agree. This change edited both halves, which broke it. Other `unreachable!`s that speak for a door in another file are the class.
- **\* A `matches!` on a kind is still the shape that hides** (`validate.rs:9659`, `:9649`, `mint.rs:1992`, `pcurve_cache.rs:9652`, `projected.rs:4940`, `props.rs:6788`; Q7, sure). The change turned several wildcard `match`es into full ones and left these, so the next kind meets them again.
- **\* `polar_arm_inf` is a second function that a caller must know to ask** (`mint.rs:1923`; Q2, Q7, likely). `polar_arm` was exact and is now an upper bound, under one name and one type, where the module next door has `SupSpeed` and `InfSpeed` for this.
- `incidence_chart` (`pcurve_cache.rs:15672`; Q5, sure) returns no chart, and ends in `_ => Ok(())`: a new wildcard in a change about wildcards. `polar_arm_inf`'s `_ => polar_arm(surface)` is the same.
- `max(a, c)` at `pcurve_cache.rs:10742`, `:12569` and `mint.rs:1898`, with `min(a, c)` at `mint.rs:1926` (Q1, sure). `SpheroidRadii` holds both numbers and says neither.
- `surfaces/spheroid.rs`, `sheet.rs`, `ring.rs` and `radius.rs` have near-equal witnesses, each with its own end enum, miss, refusal, `of`/`new`/`given`/`fixture` and lifts (Q1, likely). This is at least the third copy.
- `sphere_poles` (`chart_singularity.rs:297`) now serves a spheroid with its polar radius as `radius`; `sphere_twin` is due the same (Q5, likely).
- `chart.rs:133` says that `v`'s lever "does not" vary over a surface; the paragraph added below it says that a spheroid's does (Q4, sure). `chart.rs:383` repeats it.
- `implicit_residual`'s doc (`implicit.rs:218`) says "distance to first order near it" with no word on how near, which is the whole of m4 (Q4, likely).
- `ChartKind::Spheroid` drops both radii where each other kind keeps its own (`chart.rs`; Q7, unsure). `v_lever` then has nothing to answer with.
- `AnalyticRow::new` answers `MissingEntity` for a kind that is there (`chart_table.rs:236`; Q5, likely). Planes and splines already did.
- `Unimplemented`'s sentence names two kinds and is used for three (`props/mod.rs:960`; Q4, sure). A variant whose words list its callers will drift again.
- Doc lines that the edits left over-long or not re-wrapped: `chart.rs` `v_domain_wraps`, `injective.rs` `on_canonical_sheet`, `face_normal.rs`, `mint.rs`, `boundary_move.rs` (sure, small).
- Two worded copies of "a spheroid face, which no ... takes yet" (`injective.rs` `by_kind`, `clearance.rs` `window_of`; Q1, likely).
- Off-target: `chart_region` tells the user to "drop its rows for the finish to derive again" about a whole ball, sphere or spheroid alike (unsure).

## What I executed and what I did not

Everything at the default ε unless said. Probes: `crates/geom-brep/src/pcurve_cache/review_spheroid_v1.rs` (7 rows, all pass), `crates/sweep/tests/review_spheroid_v1.rs` (3 rows, one red for M1; the other two print), `crates/sweep/tests/review_spheroid_v1_corpus.rs`. Mutants: `review/mutants.py`.

- **Mutants.** geom-brep: the 103 library rows whose name has "spher", and the 107 such integration rows for two mutants. topo: `t1` against the 135 "spher" rows; the rest against 754 rows picked by name (spheroid, polar, period, lever, singular and the like). A survivor is one that these rows miss: **I did not run the whole suites**, which took over ten minutes a mutant.
  Red: `periodic` false, `on_canonical_sheet` true, `chart_regular` true, `polar_arm_inf` as `polar_arm`, `incidence_chart` passing (integration row only), the stretch bound at `a`, the azimuth lever at `c`, its inf without the cosine, `frame_defect` under one radius, a curvature radius given. Alive: m6.
- **Frame defect against the rounded twin.** Measured at `f64`, the two frames' gap passes the bound by up to 2.6 times on a spheroid and 1.9 on a sphere, at the size of an ulp. That is my measure's rounding as much as the bound's, so I take nothing from it beyond the axis share above.
- **Machine.** The build slot was shared with two other lanes, and the disk ran low, so the review was brought to an end early.
- **Not run:** ε = 1e-6 and 1e-12 for my probes; the mesh and STEP doors on a spheroid body, since both take a finished one and none can be finished; Python, the viewer, wasm, the demos and the tools; booleans, shell, blends and clearance against a spheroid body, for the same reason as mesh. Their refusals were read.
- **Census.** My own patterns: every `match` with a wildcard that names a kind (421), and every `matches!`, `if let`, `let else` and `==` on one (369), triaged by reading; `mem::discriminant` (none on a surface); kind names in strings, Python and TypeScript (nothing past what the body lists).
- **Other reviews.** I read no other review's branch and no comment on the PR. Process listings, taken to see whose build held the slot, showed the folder names `rev-p5` and `rev-n6` and the command lines of builds in them; I read nothing in either. The disk-space message from the orchestrator said nothing of another review.
