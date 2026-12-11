# Review of PR 9006: the squaring mints form the seam as a cross product

Frozen head `e17380004cb4e0402ce117bbe440a31bd9b1a100` (the checkout was that
sha), merge base `2c357c9f088a076e9532607064d5ca04a1314e0a`. No other review
of this PR was read or glimpsed.

## VERDICT: NOT-MERGEABLE-AS-IS

The formula change is right and does what it says: the cross form holds every
squared `f64` frame to a few units of roundoff at every width, where the old
form was `u/width` off. But the frozen head is red in four places (a doc
gate, a half-re-baselined pin, an eps 1e-12 pin the body does not count and
a tour row, all moved by this change), and the admission claim is false at
the least band.

## Findings

### MAJOR

**M1. `crates/step-import/src/recognize.rs`, `decided_frame_rows::a_recognized_frame_keeps_the_doors_bits_and_refuses_a_seam_along_its_axis` (2529-2542): red on the frozen head.** DEMONSTRATED, sure.
The pin was half moved: the decided call was re-stated with `axis * 4.0`, and
the line under it still builds `geom::Frame::new(origin, axis, axis * 3.0)`
and asserts its seam is NaN. With the cross form `3·(0.6, 0, 0.8)` has a
residual of 2.2e-16, so the "poisoned" frame is finite. The body lists this
row as re-baselined and green.
`CARGO_TARGET_DIR=/home/user/review-target cargo nextest run -p step-import --lib decided_frame_rows` → `recognize.rs:2539:13: the undecided square poisons it: Frame { ... axis: (0.6, 0, 0.8), u_ref: (-0.8, 0, 0.6) }`, 0 passed, 1 failed.
The hosted `test (kernel)` job fails the same row at default eps, 1e-6 and 1e-12.

**M2. `crates/geom-core/src/linalg/rigid_motion.rs:181`, module docs "The mint invariant": the rustdoc gate is red.** DEMONSTRATED, sure.
The module docs link ``[`MINT_UNITS`]``, a `#[cfg(test)]` constant, which does
not exist in the documented build. Hosted `lint (fmt, clippy, gates)` job
150332134963, step 17 "rustdoc (the doc gate's workspace pass)": `error:
unresolved link to MINT_UNITS --> crates/geom-core/src/linalg/rigid_motion.rs:181:48`,
`could not document geom-core`. (The item doc at 302 and the `mint_rows` docs
link it too, but those are test-only items.)

**M3. `crates/sweep/tests/section_end_poses.rs:578`, `a_section_ends_own_rounding_is_a_kernel_limitation`: red at eps 1e-12 on head, green on the merge base. An eleventh moved pin, not in the body's ten.** DEMONSTRATED, sure (that it is this PR's); unsure whether the new readings are right.
`CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --test all -E 'test(=section_end_poses::a_section_ends_own_rounding_is_a_kernel_limitation)'`: base worktree 1 passed; head 1 failed. Hosted `test (kernel)`, step 15, fails it too. Three poses changed
outcome: `(0.95, 1, 3e-5, 0.3)` now ends `Finish(ResultNotAtRest ... pcurve_map_residual 3.6e-12)`,
`(0.7, 7, 1e-4, 0.5)` ends `VolumeUncomputable ... props_chart_junction_open`, and
`(0.95, 2, 1e-4, 0.5)`, pinned to escalate `pcurve_map_residual` in
(1.7e-12, 1.9e-12) "where the finish completes the rows", now refuses at the
join (`SectionUnresolved ... carrier_endpoint_start 1.8e-12`). These are
changes of what a build returns at eps 1e-12, not last-bit readings, and each
is owed §3's question. The body's verification ran the workspace at default
eps only, which is why it was not seen.

**M3b. `demos/tour/tests/skinned.rs:67`, `skinned::start_frame::every_tube_station_is_the_normal_plane_turned_by_the_authored_roll`: red on head, green on the merge base. A twelfth moved pin, in a suite the hosted run skipped.** DEMONSTRATED, sure (that it is this PR's); unsure whether the reading is right.
`cd demos/tour && cargo nextest run --cargo-profile ci-tour --profile ci --no-fail-fast -E 'not test(=eps_regression::tour_runs_green_at_eps_1e_12)'` on head: 98 run, 97 passed, 1 failed: `station 5 at roll 0 must carry the unit tangent as its local +Z, off by 0.0000000000000010370338861126152` against the row's hand ceiling of `1e-15`. The same row on the base worktree (`-E 'test(/skinned::start_frame/)'`): 2 passed. A station's normal now stands 9.3u from the spine's unit tangent where it stood under 9u; the row's ceiling is a round number with no derivation, so this may be a pin to re-state, but it is a public-API reading that got worse and nobody has looked. The body reports "8 rows passed locally" for the tour and expects nothing to move; the merge would turn the nightly red.

**M4. Q4, "Admission is unchanged" and "a pair that is an exact multiple of its axis still refuses": false at `Band::least`, in both directions; and the least-band doors do not refuse a parallel pair on either side.** DEMONSTRATED (measured, base against head), sure on the numbers, likely on the severity.
Production doors that decide a squared seam at `Band::least`: the STEP
placement (`step-import/src/entities.rs:661`, `placement_built`, ISO
`build_axes`), `unit_line_direction` (`entities.rs:2772`), `try_plane` and
`decided_frame` with its four callers (`recognize.rs:392, 594`),
the recognized circle (`recognize_curve.rs:653`), `line_frame`
(`adopt.rs:611`) and `snapped_frame` (`snap.rs:896`). A DIRECTION is passed
as the file's raw ratios, so my probe is the placement's own call.
Reference `k·axis`, 20,000 drawn axes per cell, admitted (`Ok`) out of 20,000:

| axis family | k | base | head |
|---|---|---|---|
| unit, normalized | 1 (reference = axis) | 8,700 | 3,492 |
| unit, normalized | 3 | 12,060 | 14,669 |
| unit, normalized | 4 | 8,700 | 3,492 |
| unit, normalized | π | 12,147 | 14,342 |
| 6 printed digits | 1 | 11,219 | 13,770 |
| 6 printed digits | 3 | 17,361 | 16,244 |
| 15 printed digits | 1 | 10,948 | 10,271 |
| raw, length 0.1 to 10 | 1 | 11,329 | 13,315 |
| one zero component | 1 | 8,059 | 1,615 |
| one zero component | 3 | 11,028 | 7,726 |

(`from_axis_and_reference`, `from_aim_and_reference(UnitVec3::squared(axis))`
and `gram_schmidt` gave identical counts in every cell.) So the class is not
new and not narrow: on main roughly half of all placements whose reference
is parallel to the axis in intent are already admitted, because the
normalized aim is not an exact multiple of the stated reference. `4·axis`
refuses only for an axis whose normalization returns its own bits, which the
pin's two fixtures are. What comes out differs sharply:
- **base**: an admitted frame is not a rotation. Axis `(1, 1, 1)`, reference
  `(1, 1, 1)`: `Ok`, `u = (-0.577, -0.577, -0.577)`, `u·w = -1`. Axis
  `(0.1, 0.2, 0.3)`, reference the same: `Ok`, `u·w = 0.991`. Worst Gram
  defect over every cell: order 1. That is a `RigidMotion` that is not rigid,
  minted on main, and it is owed an issue file whatever happens to this PR.
- **head**: every admitted frame is a rotation to 2.6u, with a seam drawn
  from the rounding of the two statements (axis `(0.267261241912424,
  0.534522483824849, 0.801783725737273)`, reference the same: `Ok`,
  `u = (0, -0.832, 0.555)`). For a STEP file this is an accepted invalid
  placement with an arbitrary seam, reported as `PlacementReMinted` and not
  as `MalformedRecord`.
Individual inputs flip both ways (`(0.6, 0, 0.8)` with `3·`, `5·`, `6·`: refused
on base, admitted on head; `(1, 1, 1)` with itself: admitted on base, refused
on head). Head is the better behaviour of the two, but the unit's claim 3
("what the decided mints admit does not move at the band's edge, counted")
holds only at a real band, the body's sentence is wrong, the re-stated pin
doc ("an exact multiple of it, its residual zero") describes two fixtures,
and the importer's contract (`entities.rs:617`, "Only a degenerate pair
refuses: a reference parallel to its axis states no frame") is delivered by
neither side. No importer row feeds a parallel placement (`rg "parallel"`
over `crates/step-import` finds only the two source sites).
At the witness band the claim stands: 400,000 pairs with the part square to
the axis drawn from 0.05 to 50 times the band's zero, through
`from_axis_and_reference` and `gram_schmidt`: 93,419 admitted, 306,581
refused, the 800,000 decisions hash-identical on base and head.

### MINOR

**m5. `rigid_motion.rs` 1288 (`squared`), 2048-2056 (`gram_schmidt`), 3436-3445 (`gram_schmidt_keeps_an_exact_pair_bit_for_bit`): docs still state the old formula.** sure.
`squared` says its seam is "`u − a(a·u)` over its own length" and reasons from
"the subtraction"; `gram_schmidt` says "Evaluation order (fixed, D9) ...
`v_perp = v_raw − u·(v_raw·u)`" and explains the `−0 → +0` case by "the
residual subtracts `−0.0` from it", which is no longer why; the row's doc
repeats it. An evaluation order labelled fixed under D9 changed and its
statement did not. Rotted doc, code right.

**m6. PR body, "So `Interval` frames are bit-identical to main": false for frames stated by certified points.** sure, executed.
`squared` at `Interval` over point boxes mints at `f64` (`squared_as_stated`,
1350) and reads the enclosure, so those frames move with the `f64` form. Probe:
4 stated-point frames, 2 differ from base; 4 bracket frames, all identical.
`square_part`'s own doc is accurate; the body and the brief's Q2 are not.

**m7. `crates/geom-brep/tests/pcurve_cone_section.rs`, `FLAT_IMAGE_ULPS` 104 → 132.** likely, read only.
The third pose's envelope went 98u → 120u and the ceiling was re-fitted a
tenth over it. The constant's doc says "It says the image has not got worse";
it got 22% worse at one pose under a frame that is closer to its rotation, and
neither the doc nor the body says why (the derived-centre register is cited,
but that was equally true at 98u). This reads as raised to pass.

**m8. `crates/topo/src/torus_region.rs`, `KEPT_TORUS` 19 → 28.** unsure, read only.
The constant's own history is four units of work bringing it 142 → 35 → 25 →
19; this moves it back half way with "the same ulp-scale reading". The doc's
"still none answering against another" is restated for 28 in a parenthesis; I
did not establish that the row asserts it, or that anyone re-checked it.

**m9. `crates/sweep/tests/bool3_torus_doors.rs`, `a_boolean_on_a_torus_decides_no_ring`: the allow-list gained `curve_face_pose_belly_graze`.** unsure, read only.
The watch flags any decision whose value is bit-equal to the ring half; a
second reader now coincides (0.7 exactly) and is named. The argument (a
reading of the circle's stored radius) is plausible, but every reader at that
site name now passes the watch, so the row is weaker by one name on the
strength of prose.

**m10. PR body, the sweep: the across-lines gap is disclosed and not swept, and the helper pass missed helpers.** sure on the hits; none I read mints a frame.
The body says its pattern cannot match "across lines" and its second pass
covers only dot-first and four helper names. A dot product bound a line
earlier (`let h = w.dot(axis); ... w - axis * h`) is the commonest spelling in
the tree: `rg -nU --pcre2 'let (\w+) = [^;\n]*\.dot\([^;]*;\n(?:[^\n]*\n){0,3}?[^\n]*-\s*[\w.()]+\s*\*\s*\1\b'`
over `crates benches demos tools interval-transcendentals` gives 210 hits, 80
outside test-named files (`step-import/src/recognize.rs:1009`,
`build.rs:1234`, `geom/src/surfaces.rs:1671`, `geom-brep/src/ssi/enclose.rs:4009`,
`pair_section/cones.rs:491`, `props/curved.rs:596`, ...). The helper pass
(`perp`/`reject`/`square_to`/`normal_part`) did not report
`Vec3::reject_from` (`geom-core/src/linalg/vec.rs:875`) or
`sweep::blend::arms::perp_unit` (`arms.rs:828`). Of the twelve I read, all
are radial or tangent readings; none stores an axis.

**m11. Of ten dispositions checked, three are filed under the wrong class.** sure.
`geom-brep/src/pcurve_cache.rs:7419` and `step-import/src/recognize.rs:615`
(`radial_of`) are "a reference pre-projected, then squared by a mint", not "a
direction normalized for a reading"; `geom-brep/src/curve_face/composite/chart.rs:57`
builds a chart's three axes by hand (`[e0, e2 × e0, e2]`) and is called "not a
frame axis". All three are well conditioned where they stand (widths near 1),
so the not-this-unit verdict holds for all ten: `intersect.rs:1203, 2351`,
`on_built.rs:430`, `singularity.rs:981`, `cover.rs:1862`, `sector_face.rs:262`,
`link.rs:2967` are readings.

### NOTE

**n12. `mint_rows`, the measured figures.** sure. Over 150 seeds of the three
rows: widths worst 3.78u (the body and doc say 2.6u and "at most 2.0u"),
`every_mint` worst 11.3u (`turned_onto`), chains worst 24.5u against the bound of 32u. The
rows draw a fresh seed per run, so the chain row's margin is 1.3 and is the
one to watch.

**n13. `square_part` far outside the box.** sure, executed. Reference lengths
1e-160 to 1e300: at most 2.4u at every width to 1e-16, no overflow. At length
1e-300 the outer product falls into the subnormals: 27u at width 1e-9, 2.7e4u
at 1e-12, 2.9e11u at 1e-20 (base: 4e9u, 4e12u, order 1). Below width 1e-16
the pair is parallel in its own numbers: a share poison (0/0), the rest are
rotations with a seam from rounding.

**n14. `+0`.** sure, executed. Over 320 dumped exact frames (signed
axis-aligned pairs at three scales, with and without a part along the axis,
planar references) base and head differ in 6, each a reference's own `−0`
that the old form passed through and the new writes `+0`. So "bit-identical
to main" needs "for references with no `−0`". `v = w × u` still writes `−0`
(axis `ẑ`, a reference at 5.0 rad in the plane stated with `z = −0`: `v.z = −0` on base and head), so "a zero
component reads `+0`" is a statement about the seam alone.

**n15. Mints the rows do not draw.** sure, read only. `spun_onto` returns a
frame and is not in `every_mint_stores_a_rotation_within_its_bound`; nor are
`identity`, `world`, `world_at`, `translation`, `half_turn_x/y/z`,
`axes_xy/yz/zx`, `with_origin` (exact, so trivially within).

**n16. `crates/geom-brep/tests/pcurve_frame_premise_rows.rs`, the premise floor 1e-15 → 4e-16** against a reading of 8.4e-16. likely fine: the row scales its
radius by the defect, so the floor only keeps the premise non-vacuous. It is a
floor lowered to pass with a factor of two in hand.

**n17. `crates/sweep/tests/review_blend_k_rk_probes.rs`.** likely fine. The
fixture sat exactly on the height gate's escalation (`K·ε`) by accident, not
by design (the rows are about the wedge, and want a vector both gates admit);
moving it a billionth to the admitted side matches what the file already did
for the in-plane part. It moves every row of the file, not only the tilted
one, and `print_rk_probe`'s doc still says `u·ε + n·K·ε`.

**n18. The brief's Q8 premise.** sure. `demos/wild` has no test rows (`cargo
nextest run` there: "0 tests run"); CI and the nightly lint and build it.

**n19. `geom-core`'s other three re-baselined pins** (`F64_MAX_RESIDUAL`,
`blend_ball_side_bits`' `want + 0.0`, the editor-core old arm) are exact-bit
pins moved with their code. likely; read only, green in the hosted run.

## Per claim

- **Q1** stands (executed): base against head over widths 1e-1 to 1e-20 and lengths 1e-300 to 1e300; oracle read (the Gram defect is formed exactly and rounded once per entry, so it resolves units). Limits in n12, n13.
- **Q2** falsified in the body's wording (m6); the mechanism stands (read): one function, a `match` on `T::WITNESS`; `f64`, `Probe`, `Dual<f64>`, `Sym<f64>` run the cross form, `Interval`, `Dual<Interval>`, `Sym<Interval>` the difference, which is the natural interval extension and encloses the part for every axis in the box. Mutant M5 (cross form at `Interval`) survives geom-core's own rows.
- **Q3** stands (executed) for the seam, with n14; mutant M2 (the `+ zero` dropped) is killed by three rows.
- **Q4** falsified at `Band::least` (M4); stands at the witness band (executed, 800,000 decisions).
- **Q5** stands (executed): M1 old form restored → `the_squaring_mints...`, `every_mint...` and the hand-spelling row red; M3 normalization dropped → 11 rows red; M4 `measured_frame` never re-squares → the chain row red alone. `MINT_UNITS` is read only by `mint_rows`. Gap: n15.
- **Q6** two of ten not right (M1 red; m7 raised to pass), two unsure (m8, m9), and two more pins missed (M3, M3b).
- **Q7** falsified in part (m10, m11).
- **Q8** falsified: an eps 1e-12 build outcome moves (M3) and a tour row goes red (M3b). The 1e-12 rows of the touched crates ran in the hosted job (10,968 tests per eps): only M1 and M3 fail. The tour's other 97 rows pass on head.
- **Q9** stands (read; the hosted gates step is green): the diff touches no `running` door; `MINT_UNITS` is `#[cfg(test)]`, read by the rows' `bound()` only; `RigidMotion::residual` decides the same length at the same band and reads no bound.
- **Q10** run 48883558849 on the frozen head. `lint`: steps 3-16 green, 17 rustdoc **failure** (M2). `test (kernel)`: build green; step 13 default eps **failure** (12,348 run, 1 failed: M1); step 15 eps 1e-6 and 1e-12 **failure** (10,968 each; M1 twice, M3 at 1e-12); step 16 "the slow set did not run" skipped; step 17 doc-tests green; step 18 green. `test (app)`: all green including doc-tests. `slow set (the tests this diff adds or edits)`: green (the chain row). Skipped, so not run: demos (tour + wild), the tour walk at 1e-12, interval, tools, python suite, viewer feature, sym instrument, freecad fixtures.

## Spec deviations

- Twelve pins moved, ten reported: SILENT (M3, M3b).
- A re-baselined pin left red: SILENT (M1).
- Unit item 3 ("what the decided mints admit does not move at the band's edge, counted"): reported as holding, with one exception named; the exception is the rule at the least band: SILENT as to its width (M4).
- "No row filed": the body says the finding was ruled in place. The non-rigid frames main mints at the least band (M4) are outside the unit and unfiled.
- Tour whole-study rows stopped, `demos/wild` not run: reported.

## Style

Questions exercised: Q1 (prose grep, constants, and my own sweeps), Q2, Q3
(mutants), Q4 (prose citing the old formula), Q5, Q6, Q7. Q8 only in part: of
`rigid_motion.rs` (6,049 lines) I read the module header, the squaring and
decided mints, `measured_frame`, and `mint_rows`, not the file end to end.

- **S1 (Q1).** `rigid_motion.rs:1401` `square_part` beside `geom-core/src/linalg/vec.rs:875` `Vec3::reject_from`. The crate already has the cross-form rejection, `(onto × self) × onto / |onto|²`, with a stated accuracy contract, evidence rows (`props1_evidence.rs`) and its overflow bands written down. `square_part` is a second, private spelling for a unit axis, calls itself "the one spelling", and does not mention the first. sure. Same class, other places to look: `sweep::blend::arms::perp_unit`, `geom-brep::carrier_eq::perpendicular`, `geom-brep::tangent::perp`.
- **S2 (Q1, Q3).** `rigid_motion.rs:3402`, `to_affine_is_the_hand_spelling_bit_for_bit`: the "hand spelling" is now the implementation's expression copied, `+ Vec3::zero()` included. It pins that two copies agree; it would follow any error in the formula. likely.
- **S3 (Q2).** `real.rs:209`, `Witness`: its doc says "Two contracts read it, and that is the point", both about whether a comparison is a proof. `square_part` is a third reader that uses it to mean "point scalar or enclosure", a different question that happens to split the same way today. likely.
- **S4 (Q3).** `mint_rows`: the decided mints sit behind `if let Ok(m)` with no count, and the widths row's fixture `continue`s on a short draw. At the witness band a decided mint refuses once `width · length` is under 1e-9, so "at every width" is exercised for the decided mints only down to about 1e-8; nothing would go red if they were never drawn at all. likely.
- **S5 (Q3).** `rigid_motion.rs:5963`: the widths row builds its fixture's across direction with `square_part`, the function under test. It still went red under M1, so this is taste. unsure.
- **S6 (Q3).** M5 survives: the reason for the `Exact` arm ("the narrower") is pinned only by a sweep-crate floor two crates away (`every_station_frame_is_minted_within_its_floor`, per the body), not where the choice is made. likely.
- **S7 (Q4).** The premise "a seam along the axis is a typed refusal" is cited by `recognize.rs:590-593`, `snap.rs:889`, `recognize_curve.rs:650`, `entities.rs:617, 653` and by `rigid_motion.rs:3599` (`a_parallel_pair_refuses...`, two axis-aligned fixtures). At the least band it holds by rounding luck (M4). I think this is the second sub-case: code that drifted from what was meant, not a sentence to delete. likely.
- **S8 (Q5).** Module docs 179-197: the invariant is stated as one sentence of fourteen lines with four semicolon clauses; I could not tell on first reading which mints are claimed to hold it by construction and which by measurement. There is a doubled blank `//!` at 198-199. sure it is hard to read; unsure it matters.
- **S9 (Q6).** Measured claims with no guard at the claim site: "399,794 pairs ... none newly refused" (the admission sweep is in no row; I re-took it), "at most 2.6u" (3.78u here), "under 25u" for the largest movement. likely.
- **S10 (Q6).** The pre-existing non-rigid mint on main and the importer's undelivered refusal are disclosed nowhere and scheduled nowhere. sure.
- **S11 (Q7).** I would have put the rejection on `Vec3` (or used `reject_from`) and kept the scalar choice out of a free function in `rigid_motion.rs`; and I would not have a test-only constant that the non-test module docs must name. taste, sure it is mine.
- **S12 (Q8, accumulation).** `torus_region.rs:1516-1536` and `pcurve_cone_section.rs:893-909`: each constant's doc is a running history that this PR extends by one more parenthesis ("28 since ...", "52, 75 and 120"). The header of `rigid_motion.rs` is 300 lines in eight sections, one of them new here. likely.
- **S13 (fresh instance of the defect closed).** The unit closes "a seam formed by a cancelling difference"; the difference stays, by design, at the enclosure scalar and in every pre-projection that feeds a mint (`sweep/src/blend/arms.rs:1849`, `topo/src/boolean/factored_crossing.rs:365`, `topo/src/injective.rs:5551`, `geom-brep/src/pcurve_cache.rs:7419`). Harmless after the mint, but each is now a second spelling of a step the mint repeats. unsure.

## Rubric

- **Idiom and structure: 3.** One small function carries the change and every mint routes through it; but it duplicates `Vec3::reject_from` and branches on a marker meant for something else.
- **Test quality: 3.** The new rows kill four planted mutants and measure against an exact oracle. Against that: four reds on the frozen head, a pin that mirrors its implementation, unseeded draws with a 1.3 margin on the chain row, and decided mints behind uncounted `Ok` arms.
- **Doc and comment honesty: 2.** Three doc sites still state the old formula, one of them as a fixed evaluation order; the body's admission and `Interval` claims are false as written; the module docs do not build.

## Executed, and read only

Executed:
- Probe 1 (`geom-core` example, identical on base and head, release): 27,000 `squared` frames over 10 lengths × 9 widths; 12,000 `squared_about(_stated)`; 320 exact-frame bit dumps; 400,000 witness-band pairs × 2 doors; 60 cells × 20,000 least-band pairs × 3 doors; 80,000 printed-digit references.
- Probe 2: 14 natural parallel placements; 8 `Interval` frames.
- Mutants on head, `cargo nextest run -p geom-core --lib mint_rows rigid_motion::tests` (26 rows): M1 old form (3 red), M2 no `+0` (3 red), M3 no normalization (11 red), M4 no re-squaring (1 red), M5 cross form at `Interval` (0 red, survives).
- `mint_rows` at 150 seeds: 0 failures.
- `step-import` `decided_frame_rows` on head: red.
- `section_end_poses::a_section_ends_own_rounding_is_a_kernel_limitation` at eps 1e-12: base green, head red.
- Sweeps: bound-earlier (210 hits), `.sub`/`.scale` spellings (0), component-wise (1, a viewer tick), helper names (5 production helpers).
- The hosted run's job records and the lint and kernel logs.
- `demos/wild`: built on head; it has no rows.
- `demos/tour` suite on head at the `ci` profile (98 rows, the eps 1e-12 walk excluded): 97 passed, 1 failed (M3b); its `skinned::start_frame` rows on base: 2 passed.

Read only: the ten pins other than the step-import and sweep-eps rows (not run locally; green in the hosted run), the enclosure arm's soundness, Q9, the dispositions, `polar_distance`.

## Rows the fix pass can lift

Both go in `rigid_motion.rs`'s `mint_rows` (they use its `unit`, `units`, `SITE`).
The first is red on head and on main (M4): it states what the least-band
doors promise. The second is green on head and red with the old form.

```rust
/// A reference stated along its axis has no part square to it, at the
/// least band as at any other: no decided mint returns a frame for it.
#[test]
fn a_reference_along_its_axis_refuses_at_the_least_band() {
    let mut rng = fuzz::start("rigid_motion::mint_rows::parallel");
    let least = crate::Band::least();
    let mut admitted = Vec::new();
    for _ in 0..fuzz::scaled(2_000) {
        let axis = unit(&mut rng).get();
        for k in [1.0, -1.0, 2.0, 3.0, 4.0, 0.1, core::f64::consts::PI] {
            let o = Point3::origin();
            if RigidMotion::from_axis_and_reference(o, axis, axis * k, SITE, least).is_ok() {
                admitted.push((axis, k));
            }
        }
    }
    assert!(
        admitted.is_empty(),
        "{} parallel pairs minted a frame, the first {:?}; {}",
        admitted.len(),
        admitted.first(),
        fuzz::replay()
    );
}

/// Whatever a decided mint admits at the least band is a rotation: a
/// pair parallel in intent that its own rounding lets through is not
/// stored as a seam along the axis (main: `(1, 1, 1)` with itself
/// mints `u = −w`).
#[test]
fn what_the_least_band_admits_is_a_rotation() {
    let least = crate::Band::least();
    let o = Point3::origin();
    let mut seen = 0;
    for a in [[1.0, 1.0, 1.0], [1.0, 1.0, 0.0], [0.1, 0.2, 0.3], [0.3, -0.4, 0.866],
        [0.267261241912424, 0.534522483824849, 0.801783725737273], [0.6, 0.0, 0.8]]
    {
        let axis = Vec3::new(a[0], a[1], a[2]);
        for k in [1.0, 2.0, 3.0] {
            if let Ok(m) = RigidMotion::from_axis_and_reference(o, axis, axis * k, SITE, least) {
                seen += 1;
                let cos = m.u().get().dot(m.w().get()).abs();
                assert!(cos < 1e-15, "{a:?} × {k}: u·w = {cos:e}");
                assert!(units(&m) <= f64::from(super::MINT_UNITS), "{a:?} × {k}");
            }
        }
    }
    assert!(seen > 0, "the fixtures admit none: the row reads nothing");
}
```
