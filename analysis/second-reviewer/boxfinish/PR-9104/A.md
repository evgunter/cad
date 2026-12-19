VERDICT: APPROVE-WITH-FIXES. The two doors are built as agreed and sealed; the merge of main is clean; nothing stored moved. One MAJOR: the blanket named reads are a third way across scalars, and they carry the storing door's proof types. Must fix before merge: MAJOR 1, MINOR 1, MINOR 4 (the gate is red on the PR's own account), MINOR 5.

## MAJOR
1. **`Reads` is implemented for every `MapScalar`, so each named read carries any mapped record to `f64` or `Interval`, proof types included.** DEMONSTRATED, sure on the fact, likely on severity.
   - `geom-core/src/scalar_map.rs:209-287` (`impl<T, X: MapScalar<T>> Reads<T> for X`).
   - Probe `review_two_doors_A::probe_a_named_read_carries_a_searched_proposal_to_another_scalar` compiles: `Proposal<f64> → Proposal<Interval>` by `read_brackets()`; `Proposal<Interval> → Proposal<f64>` by `lower_ends()`, `bracket_middles()`, `point_values()`; `Proposal<Dual64> → Proposal<f64>` by `point_values()`; `Along`, `Bisected`, `Located` likewise. All four types are public.
   - This is the pair `Proposal`'s own pins exclude (`curve_face/cross.rs:414-432`, "no other scalar's proposal reaches one"; the pins try only `projected` and `included`). `Bisected`'s doc says "only a walk makes one" (`half_angle.rs:673-677`). `StoresCrossing` takes `&Proposal<Self>`.
   - `Reads`' doc says "not a crossing (no door takes the image back to a scalar)": the image is a record at a build scalar.
   - At a dual, `point_values` / `lower_ends` / `bracket_middles` are also a second spelling of the projection (claim 2).

## MINOR
1. **A named read into `f64` fails a debug assertion (poison in release) on any record holding a direction or frame at `Interval`.** DEMONSTRATED, sure. Three rows red at head: a `UnitVec3`, a `Curve3::line`, a `Frame` (`unit_vec.rs:491`, `rigid_motion.rs:1816`, "no read carries a … into a lane"). The docs say "every record with a map has them" and "NaN where it has none". `Curve3::stated_lower_ends` (`geom/src/scalar_lift.rs:376`) is public over `T: Bounds` and hits the same arm on a line at `Interval`; its one caller guards by witness kind, its bound does not. No production call reaches it today (nets only).
2. **One spelling of the projection: false.** BY-INSPECTION, sure on the list. Fifteen hand-written dual→base views, not eight. Beyond the merge report's: `geom-brep/src/extent.rs:284` `ExtentBall`, `:1085` `LeverBounds`, `:1645` `Spread`; `enters.rs:277` `OutwardNormal`, `:331` `ReferenceNormal`; `conic_bend.rs:108` `ConicBend`; `geom-core/src/predicate.rs:1032` `Lever` (all public). Each is single-parameter, fields scalars/points/one another: a second spelling the derive could be. Only `topo/src/region.rs` `Leg<T, C>` cannot (second type parameter). `Reading`/`DividerReach`/`Round` need `HoldsNoScalar` on a band or flag; not checked whether one is certificate-kind. No row holds the list.
3. **Rows that cannot see a bracket read deciding.** DEMONSTRATED (mutants; table in `review-probes/two-doors-A/README.md`).
   - Bracket read at `Interval` answering the middle: five `geom` conic-box rows red, no `geom-brep` row (its seven `read_brackets` sites are exercised on point intervals only).
   - `certified_points` answering a wide value's lower end: no row of the three crates; my row added.
   - `NurbsCurve3<Interval>::bracketed` made the identity: no row. `a_bracketed_net_keeps_its_ends` cannot tell the carry from doing nothing.
   - `topo`, `sweep` and the slow set were not run under mutants.
4. **The hosted gate is red on the PR's own account.** DEMONSTRATED (run 50511687591, head sha confirmed), sure. Kernel step 13: two fast-set time bars, `sweep::all m5_pr12_fix_pass::f2_every_corner_face_of_a_hexagonal_prism_is_tier3_valid` 0.304 s and `…::f4_an_oblique_trihedron_builds_and_passes_tier_3` 0.285 s against 0.25 s; the bar applies because the diff edits that file. Not in the author's report. Not measured whether the rename slowed them.
5. **PR body stale.** BY-INSPECTION, sure. CI section cites run 49086194858 on `bf1a8e92ac` (failed, old head); "What changes" still describes `SurfaceImage`, `geometry()`, `stated_fixture_at`; names two rows not in the tree and `work/green/main-red-two-topo-source-gates-…`, which does not exist; "22 sites" and "harmonic (3)" predate the merge; line 36 says `map_approx` carries a certificate (it carries the spec). **It reports no differential at all**, which the brief required.
6. **`LoopEdge::lifted`** (`geom-brep/src/props/mod.rs:358`) is a public closure crossing of a record, on no list. BY-INSPECTION, sure. Public fields, so under the 03:23 ruling it may stay, but it must be named. Its caller `quad_lane.rs:226-231` `certified_edge` reads the carrier by `read_brackets` and `t0`/`t1`/points by `Interval::from_certified`: two reads of one record, different decoration.
7. **`work/green/main-red-a-dual-interval-copy-out-row-overflows-…`** is titled a main red, P1. DEMONSTRATED: the row passes hosted at all three eps and passes locally at head and base at the gate's profile; it overflows only at opt 0 with `RUST_MIN_STACK` unset. The row states neither, and its "outgrew … after 209bca61a4" is an unmeasured cause.
8. **Tier-3 row's site list is stale after the merge** (`certified_edge` absent, `rim_face` gone, `harmonic` 2 not 3, `ssi/certify.rs:2837` and `boxes.rs:172` not on it). BY-INSPECTION, sure.
9. **`knots-and-weights-lift-…` row** does not say the target can be a dual. DEMONSTRATED (outside crate, no features): `Knots::lift(|x| Dual64::new(-x, 1.0))` and `Weights::lift` mint values `new` refuses.

## NOTE
- Claim 3 holds, read: 12 production inclusions plus the tour's, each stored `f64` geometry (nets, carriers, frames, a direction); none a certificate. Dual target E0277, pinned and red under mutant M3.
- Claim 4 holds as ruled: one read, a sentence per scalar (`real.rs:2475-2482`), owed marker at `sym.rs:5691`, `f64` through `Encloses::point`. At `Sym` it is the named debt, outside the read door. The merged sites build the read record and decide nothing there.
- Claim 5: certificates have no map (pins for `SpanTurn`, `LocusCertificate`, `PcurveCertificate`, `RowCertificate`, `OffsetCertificate`; M8 turns the last red). `ApproxSurface` holds none; `copy_out` differs from main's by the re-spelling only and earns at the target.
- Claim 7: `&X` impl gone; the lifetime pin fails with "MapScalar maps a stored record, which borrows nothing" (compiled outside the tree). Sure.
- Claim 8: `minted` goes through `Knots::map` and `NurbsCurve3::new`; `squared_as_stated` is private. Row matches.
- Claim 10: clearance's 648-line block is byte-identical to main's. Four production `.geometry()` removals (`cell_region.rs:124`, `clearance.rs:5406`, `:5588`, `pcurve_cache.rs:5591`) are unitemised in the merge report; they restore main's behaviour.
- Claim 13: kernel's one failing row `enclosure_mints::every_variant_of_held_is_a_named_mint` is main's and filed (`work/splice/held-gained-located-…`); the author's report omits it. Slow set 534/536: `certified_endpoint_census` (seven-file drift identical on base and head; I found no open row for it) and `raw_door_census` (filed). Doc-tests green hosted.
- `impl HoldsNoScalar for Closing` (`composite/walk.rs:957`): a proof-mode tag, where the trait says no certificate is one. Unsure.
- `Size`/`Radius`/`HalfAngle`/`RingTorus::lifted` take the caller's sealed lift; `UnitVec2::lifted<U: PlaneUnitTarget>` can target a dual from `f64`. Pre-existing, outside "two doors" as stated. Likely.
- Unit row closed 2026-12-13 inside an unmerged PR; `work.py lint` is clean. Unsure whether the date matters.

## Spec deviations
- Reported: the bracket read; fixture doors under `test-support`; the pin stated against `walked`.
- Silent: no differential; the two time-bar reds; the `Held` red; seven further hand views; `LoopEdge::lifted`.

## Rubric
- Idiom/structure 3: sealed walks and the derive are clean; a blanket trait re-opens what they close, and fifteen hand views remain.
- Test quality 3: every pin fails for its stated reason and six of nine mutants are seen; three are not.
- Doc/comment honesty 3: several sentences describe the pre-merge tree.

## Style
Exercised Q1, Q2, Q3, Q4, Q5, Q6, Q8 (`scalar_map.rs`, `lift.rs`, `value_view.rs`, `geom/scalar_lift.rs` whole). Q7 below.
- `geom/src/scalar_lift.rs:176` "A `Surface::Approx` projects to its spec": stale. sure.
- `geom-core/src/scalar_map.rs:19-24` says `ApproxSurface`'s spec is destructured with no `..`; `approx.rs:275` `spec_at` reads fields by access, so an added field compiles unmapped. sure.
- `geom-core/src/lift.rs:179-183` `Walk`'s doc lists `ValueChannel` and a test-build recorder; there are seven shipped walks. sure.
- `geom/src/places.rs:125,133`: the macro's `$read` hook has no user since `geometry()` went. sure.
- `topo/src/clearance.rs:5363-5377`: `Lift::of` restates `lift::Brackets::of`, and `brackets` walks the record twice when one bracket is uncertified. likely.
- `geom-brep/src/certify.rs:3259` and `:3276-3277`: a local `point` closure restates `CertifiedPoint` beside the named read. likely.
- About 167 direct `Interval::from_certified` lines remain in production beside `bracket_read`, with a different decoration and no owed marker at `Sym`: two spellings of the lanes' bracket read. A class; sweep `topo/src/cell_region.rs:400` first. likely.
- `bracketed` still caps decoration at `Def` while `read_brackets` at `Interval` no longer does. unsure which is meant.
- `Line::without_tangent` (`curves.rs:790`), `ConicArc::without_tangent` (`bound_side.rs:493`): second names for `projected()`. `.map(Real::without_tangent)` beside it is widespread (`vtxfac.rs` 33, `join.rs` 17). sure.
- `Arc2` derives `MapScalar` and keeps a public `map`. sure.
- `scalar_map::Reads` and `curve_face::cross::Reads` (an enum) share a name. unsure.
- Q7: I would have made the reads opt-in, as `Included` is, rather than blanket. likely.
- The unit row's last line sends the reader to the PR body for the census; a body is not a file, and this one is stale. likely.
- Off-target: `geom::OffsetCertificate` has public fields (`approx.rs:93`). `sweep/tests/review_copy_out_1.rs:11-13` still says "RED on the reviewed head (1bf887b6e0)". `Knots::map` holds a plain `assert!` (`knot_values.rs:339`, from October). sure, none the PR's.

## Executed
- Differential: box, union, filleted box at `f64`, `Interval`, `Dual64`, `Dual<Interval>`; builds, copy-outs, finish verdicts by `Debug`; base and head files identical, 137,412 lines. PR 8523's seven copy-out rows pass on both.
- Baseline at head, per-PR set of `geom-core`, `geom`, `geom-brep`: 5400 run, one red (the `Held` row).
- Nine mutants in three builds, rows and doc pins.
- Pin fixtures compiled outside the tree; shipped-build probes (`walked(&closure)` E0277, `Stated` absent, `Inclusion::new` private; `cargo check --lib` of four shipped crates with no features).
- Hosted run read at step level, three failing jobs' logs.
- Not run: `topo`/`sweep` under mutants; a mutant on `copy_out` (main's code, re-spelled); the tour differential; the author's 177/178 and 95/96 counts.

## Pushed: `boxfinish/review-two-doors-A` @ bcf0ed00c0
`crates/geom-brep/tests/review_two_doors_A.rs` (+ its `#[path]` line):
- `probe_a_named_read_carries_a_searched_proposal_to_another_scalar`: GREEN at head, which is MAJOR 1; stops compiling when the reads are closed to proof types.
- `a_direction_at_interval_reads_its_middles`, `a_line_at_interval_reads_its_point_values`, `a_frame_at_interval_reads_its_lower_ends`: RED at head (MINOR 1).
- `an_approximating_surfaces_projection_keeps_its_description`: green; red under the Approx-demotion mutant.
- `a_wide_number_has_no_certified_point`: green; red under the certified-points mutant.
`review-probes/two-doors-A/`: `mutants.py`, `copy_out_corpus_dump.rs`, `README.md` (mutant table).

Holding for a delta read.
