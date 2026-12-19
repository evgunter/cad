NOT-MERGEABLE-AS-IS. One row green on the merge base is red on the head and the gate never ran it; hosted `gate ok` is red on the diff's own account. Both fixes are small. No stored number or verdict moved, and the doors hold from outside.

## MAJOR
M1 DEMONSTRATED. `geom-core::all enclosure_mints::every_enclosure_the_door_admits_inside_is_on_the_roster` passes on eb7d6574d6 and fails on the frozen head (both trees run here, CI profile).
- Payload: "a spelling that hides an implementor of `Encloses`: crates/geom-core/src/scalar_map.rs: names `Encloses` and implements a macro metavariable: `impl HoldsNoScalar for $t`".
- Raising site (`enclosure_mints.rs`, `implementors`): the row reads the bare name `Encloses` for main's `geom_core::solved::Encloses` (solved.rs:307). The inclusion's target is a second public trait of that name, `geom_core::lift::Encloses` (lift.rs:198). The merge put both in one crate (solved's is absent at 4e3fa7b13b^1, lift's at ^2).
- Past the macro spelling the roster comparison would next read `Encloses for Interval` (lift.rs:208) as an unrostered implementor (read, not run).
- Hosted never ran it: 0 mentions in the kernel job's log and in the slow set's. Neither the author's report nor the merge report names it.

## MINOR
m1 DEMONSTRATED. Hosted run 50511687591 (gating merge 33f8c69 of the head into main 958d510035) concluded failure. The diff's own red: the kernel job's fast-set bar on `sweep::all m5_pr12_fix_pass::f2_every_corner_face_of_a_hexagonal_prism_is_tier3_valid` (0.304 s) and `f4_an_oblique_trihedron_builds_and_passes_tier_3` (0.285 s), bar 0.25 s because the diff edits 2 lines of that file. Not slower than base on this box (head 0.36/0.33 s, base 0.69/0.46 s, different load).
m2 DEMONSTRATED (claim 1). `geom_brep::props::LoopEdge::lifted<U>(&self, carrier: Curve3<U>, f: impl Fn(T) -> U)` (props/mod.rs:358) is public and moves a record between scalars by a caller's closure. It came with main (absent at 4e3fa7b13b^1).
- Probe from an outside crate, shipped features: an `f64` edge into `Dual64` through `|x| Dual64::new(-x - 7.0, 3.0)` gives t1 = Dual { -8, 3 }.
- Its fields are pub, so it is the 03:23 ruling's kept class, but it is unlisted: the merge's census re-ran the name sweep, not the `Fn(T) -> U` sweep. `VertexPoints::map` (props/mod.rs:244) likewise.
- Its two production callers are generic bracket reads spelled around the named read: `quad_lane::certified_edge` (carrier by `read_brackets`, interval and vertex points by an `Interval::from_certified` closure; the merge report says it "reads brackets") and `props.rs:5695`.
m3 DEMONSTRATED. A named read of a record holding a direction or frame at `Interval`: `point_values`, `certified_points`, `certified_points_whole`, `lower_ends`, and pub `Curve3::stated_lower_ends` on a line.
- Debug: panics (unit_vec.rs:491, "no read carries a direction into a lane"). Release: all NaN, and `certified_points_whole()` answers `Some` of a NaN direction or frame where every bracket is a certified point.
- That contradicts its doc ("where every number has one, and `None` otherwise") and the closed rigid-motion row's "no shipped door types a mirror or a NaN frame as a `RigidMotion`", the sentence `reads_proper`'s not-a-number half was deleted on.
- The walk's behaviour predates the unit. New: the blanket `impl Reads<T> for X` and `stated_carrier` becoming pub (its one caller guards the witness kind). No production site reaches it; `certified_points_whole` has no caller at all, though the PR body's table lists `node_ends`. `sure` on behaviour, `unsure` whether a poisoned motion reaches the gather.
m4 BY-INSPECTION (claim 2). Each named topo reading is a field-by-field `Real::without_tangent`: a second spelling the derive could be, given `HoldsNoScalar` for `Band`/`NoReach` and a map for `Mat3`. The one thing a derive cannot say is `BoundSupport::Extent`'s `unreachable!` outside tests. `likely`.
- The blind-spot list is short by seven, all pub: geom-brep `OutwardNormal`, `ReferenceNormal` (enters.rs:277, 331), `ConicBend` (conic_bend.rs:108), `ExtentBall`, `LeverBounds`, `Spread` (extent.rs:284, 1085, 1645), with main; geom-core `Lever::without_tangent` (predicate.rs:1032), on the PR's side before the merge.
- `Size`/`Radius`/`HalfAngle`/`RingTorus`/`SpindleSheet::lifted(&impl Lift)` and `try_lifted` stay pub. Outside geom-core only `ValueChannel`, `LowerEnd` and `CertifiedPoint` can be built, so the map is still fixed by type; it is claim 1's letter only.
m5 DEMONSTRATED (claim 14).
- `work/green/main-red-the-pinned-corner-wall-at-interval-refuses-uncertified-departure-not-collapsed-chart.md` (the PR's, open P1) duplicates main's `main-red-a-pinned-corners-wall-at-interval-refuses-on-the-departure-arm-...`, closed 2026-12-17 by PR 9519; the test is not among the hosted slow set's failures.
- `main-red-a-dual-interval-copy-out-row-overflows...` (P1): at CI's profile the row passes on head and base with the default stack here, and on hosted (0.198 s). Its red needs opt-level 0; it is no gate red.
- The tier-3 row's "22 sites" is dated 12-13 and the merge moved its members (`certified_edge` added; `harmonic` has 2 calls). `likely`.
m6 (claim 12). No row named any of the seven named reads. Five pushed (below).

## NOTE
n1 (claim 10) clearance hunk 2: main's Selects/Buried block is line-identical in the merge (diff ^2 to merge). Four of main's doc lines above `stated_carrier` ("The door's WIRING...", main 8072) went with it; they were orphaned on main.
n2 DEMONSTRATED. `Included` is open: an outside crate derives `MapScalar` on a record with a `residual_bound` field and writes `impl Included for Mine<f64> {}`. "Geometry only" rests on each crate's restraint; certificates stay out because they have no `MapScalar`.
n3 The author's "177/178" omits `enclosure_mints::every_variant_of_held_is_a_named_mint`, red on base with the same payload (main's; `work/splice/held-gained-located...` exists), and M1. The PR body's upper half still describes `SurfaceImage` and `stated_fixture_at`; its inclusion count of 11 is 12 with `one_stated_conic`.

## Claims with no finding
- 3: sealed. Probes: `included::<Dual64>` E0277; `Inclusion::new` private; an outside `impl Encloses` E0117; `fixture_at` and `Embed` absent without `test-support`; `test-features-dev-only.sh` OK. The 12 sites are geometry by type (read).
- 4: `bracket_read` is the inclusion's point at `f64`, `self` at `Interval`, the `f64`'s at the probe, and at `Sym` `from_certified` under an owed marker naming the tier-3 row (sym.rs:5691). The merge-written sites enclose and decide nothing on the read (8 read of about 22).
- 5: pins for `Certificate`, `SpanTurn`, `LocusCertificate`, `PcurveCertificate`, `RowCertificate` (pcurve_cache.rs:5830) and `OffsetCertificate` (scalar_lift.rs:72, 79), read. A surface holds no certificate by type; the copy-out earns through `SurfaceSlot::certify_by` (copy_out.rs:299); `an_approximated_caps_copy_earns_its_certificate` green on both trees.
- 6, 7, 8, 9: the carries stay at one scalar by signature; the `&X` impl is gone (`&'static bool` E0277) and the lifetime pin fails with "MapScalar maps a stored record, which borrows nothing"; `minted` rebuilds through `NurbsCurve3::new` over `Knots::map`; nothing public mints a refused value beyond the P1 row's two. Receipts: 0 `fn map_scalar`, 0 `crossed_to`.
- 11: my differential, 13 rows: the copy-out's Debug and its finish for box, union and fillet at `f64`, `Interval`, `Dual64`, `DualInterval`, and the approx cap. Identical hashes on base and head. The tour was not re-walked here (hosted tour jobs green).
- 13: the endpoint census drifts in the same 7 files with the same counts on base and head. Hosted slow set 534/536: that census and `profile raw_door_census::no_production_source_writes_a_vertex_table` (filed). Kernel 15334/15335 at each eps: `every_variant_of_held`.

## Mutants (geom-core + geom suites, 2250 tests; topo and sweep rows not run under mutants)
- Bracket read collapsed to its lower end: red `curves_boxes::wide_bracket_ellipse_box_contains_every_realization`, `curves_directional_extent::the_interval_door_contains_every_realization_of_a_wide_bracket`, `curves_n3r2_probes::n3r2_bracket_rectangles_on_the_axes_stay_sound` and `n3r2_interval_box_dominates_every_realization_ascending`, `n3r1_probes::n3r1_interval_brackets_are_dominated_by_the_box`, and mine.
- Inclusion admits `Dual64`: red doc pins lift.rs:194 and scalar_lift.rs:50.
- Fold skips an axis: red `a_folded_frame_keeps_every_bit_but_a_zeros_sign`.
- Walk demotes `Approx` to its fit: red `approx_walks_as_its_payload`, `n1r2_approx_lift_evaluates_to_source`.
- Uncertified bracket not noted; a wide value's certified point answered by its lower end: red only in my rows.
- SURVIVES: `bracketed` as the identity (`a_bracketed_net_keeps_its_ends` compares ends only).
- SURVIVES: a walked description's base read off the fit (the row's fixture has base == fit and never reads the projected description).
- Not run: the copy-out carrying a certificate (topo's test crate is about 7 GB and 25 min a rebuild here).

## Spec deviations
Reported and better or scheduled: the closure pin stated against the walk; the bracket read. Silent: M1, m2, m4's seven, n1.

## Rubric
- Idiom/structure 4: sealed walk, target fixed by type, checked from outside.
- Test quality 3: carry and projection rows catch their mutants; the named reads had none; two survivors.
- Doc/comment honesty 3: stale `Walk` doc, module doc, PR body top half, one closed-row sentence.

## Style (exercised Q1, Q3, Q4, Q5, Q6, Q7, Q8; Q2 lightly; Q8 on scalar_map.rs, value_view.rs, lift.rs whole)
- Q1 `sure`: two public traits named `Encloses` in geom-core (solved.rs:307, lift.rs:198).
- Q1 `likely`: clearance.rs:5363 `Lift::of` re-spells `lift::Brackets::of` (lift.rs:350). certify.rs:3255's `point` closure re-spells `CertifiedPoint` beside `certified_points(chart)`.
- Q1 `likely`: about 140 production lines read a scalar's bracket as `Interval::from_certified` (capped at Def) beside `bracket_read` (uncapped): two spellings in one lane (`QuadLane::lift` against `lift_carrier`). I found no reader of the difference.
- Q5 `sure`: lift.rs:175 says `Walk`'s walks are `ValueChannel` and a test recorder; seven ship.
- Q5 `likely`: scalar_map.rs:19 says `ApproxSurface`'s spec is destructured by name; `spec_at` (approx.rs:275) reads `self.` fields. pcurve_cache.rs:5823 still says a surface maps to "an approximating surface's spec".
- Q7 `sure`: places.rs:124 `value_views!` keeps a `$read` arm nothing uses.
- Q3 `likely`: the two survivors' rows.
- Q7 `unsure`: clearance.rs:5372 `brackets` walks the record twice on a refusal to set one flag.
- Q4 `likely`: the rigid-motion row's sentence (m3); rigid_motion.rs:5981's label still reads "map_scalar".
- Q8 `unsure`: the blanket `Reads` gives `EdgeCurve` and `PcurveCache` seven reads whose image is a spec or a row image.
- Q7 `unsure`: copy_out.rs:150 `unreachable!` in shipped code (main's) against `[failure.taxonomy]`.
- Class: hand projections and closure maps arriving with a merge are found by name sweeps only; I would re-run both sweeps at every merge of main.

## Executed
Builds of head and base at CI's profile; the outside probe crate (11 bins, debug and release); the differential; the copy-out rows on both trees; two mutant batches with doc pins; the hosted run at step level with both failing logs.

## Rows pushed
`boxfinish/review-two-doors-B` at c6d38e2ebd, `crates/geom-core/tests/review_two_doors_B.rs` (clippy -D warnings clean, green on the head):
- `the_bracket_read_is_the_inclusion_at_f64_and_the_value_at_interval`: red where the `f64` read parts from `included` or a bracket read moves an end.
- `a_whole_bracket_read_refuses_one_uncertified_number`: red under the collapsed read and the unnoted uncertified bracket.
- `a_certified_point_is_read_only_off_a_certified_point_bracket`: red under a wide value answered by an end.
- `the_f64_shadows_read_the_end_the_middle_and_the_point`, `a_dual_records_shadows_are_its_projection`: red where a shadow reads by another's rule or reads a tangent.

Holding for the delta read.
