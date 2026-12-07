
**Verdict: NOT-MERGEABLE-AS-IS.** One acceptance failure (MAJOR 1) whose fix moves the lattice window of every face; everything else is MINOR or below. Nothing refuses, folds, opens or panics on the head in anything I built.
(The PR's head has since moved to 6437641af6; I reviewed the frozen head only. No other review's work seen.)

## Claims
1. One route — **falsified in part.** No code asks "is this a rectangle"; retired symbols and the six variants are gone from all code (grep, whole tree). But a loop's place in its chart has second statements in mesh: MAJOR 1's corner read, and `on_their_rows` (MINOR 5).
2. Two emitters — **held.** 7,584 cylinder and 4,032 cone face-meshes equal the base's count before the split; none refuses.
3. Counts — **falsified** (MAJOR 1). Instrument: MINOR 6.
4. No refusal — **held.** ~13,000 meshes a side (375+ bodies through revolve, extrude, boolean; 3 placements; δ 3 to 1e-4): zero refusals, panics or hangs on the head.
5. Page promises — **held** on those: every head mesh passes `check_mesh` and `check_winding`, sampled deviation ≤ 1.0005 δ, signed volume positive. admesh not run.
6. Refusals — **held.** Probed the one "refusal became a mesh" row (mesh10r2's reparametrised split child, φ = 1e-12): closed, 0.69 δ; larger φ refuses at `set_edge_curve`.
7. Chart table — **held**, with the doc caveat in Style. The zero-speed bypass is sound (it only changes a refusing run's payload from NaN to a count) and pinned: mutant red on `survives_denormal_delta_typed_overflow_on_curved_bodies`.
8. Rows moved — **mostly held**; MINOR 4, 7 and the slit-band note in Style.
9. Time — **corrected.** Suite and tour not re-taken. Per body, two paired single-thread runs: cylinder 0.7–0.8×, cone 0.8–0.9×, sphere 1.2–1.5×, torus 1.2–1.5×, spindle up to 1.6× at δ ≤ 1e-3; probe total 76 s → 105 s (NOTE 8).
10. Docs — **mostly held**; stale sentences in Style.
11. Strand sweep — **corrected**: prose in other crates and one stranded `pub mod` (Style).
12. `on_their_rows` — **held as sound, and general**: with it off, my thin lemons (bulge 0.02 and 0.002, every revolve, placement, δ) refuse `PastPole`, 336 meshes; horns and footballs do not move at all. Nearest-copy off: 288 horn meshes refuse, and 2 sweep rows go red. But see MINOR 3.
13. Ported rows — **held** (same 238/0 totals as the base's constants, same watertight-and-volume check), except MINOR 4 and 7.
14. Gates — **held** (lint job green on the parent; diffs read).
15. Refused bodies — **held**: the PR's four match the census; `shell10_r2`'s body read and is invalid by construction. Tiers not re-run by me on the others.
16. CI attribution — **held**: job log read; the three red rows differ from their tables in files this unit does not touch.

## Findings
**MAJOR 1 (DEMONSTRATED). Rectangle faces take more triangles on the head where no page promise was broken; "No face is greater anywhere" holds of the census only.** `crates/mesh/src/trimmed.rs`, `tessellate_trimmed` (the box from polygon min/max) and `trim_polygon`.
- `union(block 4×4×1, ball_poled_z(0.5, (2,2,1.0)))`: sphere face 26 → 40 at δ 0.1–3. `subtract(donut R2 r0.5, block(6,4,6) at (−3,0,−3))`: torus [34,34] → [34,48], [46,46] → [46,66]. Base meshes closed, wound, within δ.
- Cause, printed on the head: the rim's image holds `V = 0.0` exactly and `Lift::joint_point` gives exact corners, but the lane evaluates each image at its ends and boxes the points: v = (−2.2e-16, π/2), and at a step of exactly π/4 `ceil` lays 2 rows for 1. This is the PR's own named cause for the fillet bands, on the new lane. Mesh calls neither `Lift::joint_point` nor `Lift::window`; DESIGN `[one-way.places]` puts every joint's chart point and window on the lift.
- Probe totals, rectangle faces before the split: sphere 24 greater / 33 fewer, torus 18 / 153, spindle 17 / 9.

**MINOR 2 (DEMONSTRATED).** Thin-lemon wedges at δ 3: 2 → 6 or 12. One fold round fires. The base's mesh there has negative signed volume (−6.7e-6 against +5.0e-4), so this is probably page-required, but the PR names no such face. `one-element-grid-axes-drop-schedule` is closed while `lattice_candidates` still drops 5 or 8 computed columns on these faces.

**MINOR 3 (DEMONSTRATED). The unit's new code is pinned by no row I could make red.** `on_their_rows` removed: mesh 564/564 green, and 43 sweep/step-import football, horn, lemon and poleguard rows green at default ε. One-row floor removed: mesh 564/564 green. Neither `on_their_rows` nor `on_one_meridian` has a unit row. Not completed (the worker was killed): the floor against sweep's lemon rows, and `on_their_rows` at ε 1e-6.

**MINOR 4 (BY-INSPECTION, grep).** `walk::overused_identified_edge_in` lost its only rows with `curved.rs`; its doc still says "a row pins that, since `n > 3` is a mutant". No test calls it.

**MINOR 5 (BY-INSPECTION).** `trimmed::on_their_rows` is a mesh-side rule for a joint's chart point, against the letter of DESIGN `[one-way.places]` ("a second place is a defect"). The item did not name it.

**MINOR 6 (DEMONSTRATED). Census.** 1,248 sweep base rows (288 curved-lane) have no after row (`the_annulus_builds_at_random_azimuth_pairs`, a chamfer row) and are absent from the PR's table. `compare.py` never reports after-only rows and resolves key collisions first-wins; forced-first-guess runs collide with natural ones too, not only minted twins. Step-import, pncad and wild bodies are outside it.

**MINOR 7 (BY-INSPECTION).** `curved::tests::the_ball_face_beside_a_slit_meshes_as_the_whole_sphere` retired with no port.

**NOTE 8.** Time, as claim 9: the PR's totals hide a 1.2–1.6× per-body cost on doubly curved faces.
**NOTE 9.** "Fewer" is far wider than 7 torus faces: 195 faces in my probe, mostly under an oblique placement, spheres and spindles included; the PR says those are equal. Cause not verified per face.

## Spec deviations
- Reported by the PR: `on_their_rows` (not in the item); census key collision; tess-meter probes; no frames.
- SILENT: greater faces exist (MAJOR 1, MINOR 2); the corner and window are read off image ends, not the lift; the lattice arm still reads straightness off carrier kinds (`carried_by_a_line` in `developed_runs`) though the item says image forms; 1,248 unmatched census rows; the retired fan-census and slit-ball rows.

## Rubric
- Idiom and structure: 4. Route is plane or chart, one choice of emitter; but the walk's shape is decided twice and corners are read where the lift already answers.
- Test quality: 3. Ports are faithful; the two new mechanisms survive removal in every suite I ran, and a surviving census lost its rows.
- Doc and comment honesty: 3. In-crate sweep is good; several sentences now false (below).

## Style
Questions exercised: Q1, Q2 (greps run over the touched files), Q3 (mutants), Q4, Q5, Q7; Q8 only in part — `trimmed.rs` read at its header, the diff, the emitters, polygon and singular code, not end to end.
- Q1, sure. The fix mints the defect it closes: the item retires `loop_polygon` for "its own tie rules at poles", and `trimmed.rs:2553 on_their_rows` is a new mesh-own tie rule at poles (nearest periodic copy). Sibling: `one_location_per_branch`.
- Q1, likely. Two spellings of "straight side" in one file: `straight_row` (lift form, walk) and `carried_by_a_line` (carrier kind, `trimmed.rs:728`, lattice).
- Q1, sure. `walkable` decides the walk's shape, then `walk_face` re-derives it and `unreachable!`s on disagreement (`trimmed.rs:3822`); `straight.get(ek).copied().unwrap_or(false)` defaults silently.
- Q4, likely. `walkable`'s doc says a face whose apex the band cannot decide takes the lattice; `face_polygon` runs first and `singular_vertices` refuses that face `SingularUndecided`, so the `Err(_) => Ok(false)` arm looks dead since the call moved from the route.
- Q5, sure. `tessellate`'s `# Errors` still lists "a curved face whose iso domain is not its own UV rectangle" (`tessellate.rs:177`).
- Q5, sure. `chart_table.rs` header says the table states the pole guard; the code is `trimmed::repeat_columns`, and the floor's predicate is `trimmed::on_one_meridian`.
- Q4, sure. `topo/src/pcurves/lift_agreement_rows.rs:237` still names `mesh::walk`'s `unwrap_tie` as the pinned exception and searches for its spelling; that row's own "what this guard cannot see" describes `on_their_rows`.
- Q4, sure (class; look in every crate's prose about mesh). `geom-brep/src/props/mod.rs:106`, `props/curved.rs:281` and `:794` (`curved::iso_rectangle_shape`), `sweep/src/test_support.rs:887`, `step-import/tests/split_iso_side.rs` ("available to the walk"), `mesh/tests/review_m2_pr6_walk_shapes.rs:102`, `mesh/tests/all.rs:215`.
- Q7, sure. `pub mod walk` (`lib.rs:315`) now exports nothing public, and holds no walk.
- Q1, sure. One lane, two names: `trimmed`, `Lane::Trimmed`, `TrimmedFace`, "the trimmed lane's steps" (`trimmed.rs:547`) beside "the chart lane"; "the walk" means the ruled walk in some comments and the loop traversal in others (`trimmed.rs:941, 1214, 2425`).
- Q7, unsure. `TessellateError::write`'s `_at` is read by no arm now; `Routes`/`Routed`/`Lane` carry a two-valued choice the surface kind already makes.
- Q3, unsure. `the_one_slit_band` dropped its participation assert (a meridian point between two rows), so its reach assertion may no longer be about its subject.
- Q6, likely. The measured claim "the lift stores π/2 exactly" is true of revolve rows and false of the evaluated ends the lane reads; nothing guards it.
- Q2, unsure. `.config/nextest.toml` records 1.63 s for the K-stream row the PR times at 0.39 s.

## Executed
- Differential probe, my own crate, release, against merge-base a567e859fd and the head: 8,502 + 4,530 meshes a side, with a pre-split counter and debug prints in scratch copies.
- The same probe with `on_their_rows` off and with its nearest-copy rule off.
- Mutants on the head against the full mesh suite: `on_their_rows` off, floor off, zero-speed bypass off; `on_their_rows` off and nearest-copy off against 43 sweep/step-import rows.
- The unit's `compare.py` on its data, plus my own strict join.
- CI check runs and the kernel job log for 57dafdda579.

## Read only
The item, page, plan, PR body; diffs of mesh `src`, gates, bindings, step-import and sampled tests; the census instrument's source. Not done: the census re-taken with its instrument, the suite and tour times, admesh, any render, tiers on the refused bodies, `trimmed.rs` end to end.

## A row worth keeping
`revolved_about_y([(0,−1) bulge 0.02, (0,1) bulge 0], Full and Partial(π+0.5))` at δ 0.3 and 0.01: meshes, `check_mesh`, `check_winding`. It is red without `on_their_rows`. And MAJOR 1's boss, pinning the sphere face at 26 triangles at δ 0.3, for whatever fix reads the corner from the lift.
