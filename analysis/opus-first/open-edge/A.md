# Review of PR 10868, "an edge is legal where its faces part" (947b27bf632 against 06016897caa)

## Verdict: NOT-MERGEABLE-AS-IS

The rule itself held. I found no body with opposed normals let through, no missed self-contact, no wrong merge and no wrong body. What stops the merge is around it: five slow-set tests that are green on the parent are red here and the PR names none of them (M1), its statement that every scanned sketch "is cut, joined and re-validated beside the joint" is false for most undecided joints and unrecorded (M2), and the join that the unit adds for those joints is tested by nothing (M3). None needs a redesign.

**I was interrupted** by a usage limit and a container restart after the main evidence was gathered. Nothing already finished had to be repeated. I had to start again only what was still open: I re-read the verdicts of the last sweep run, rebuilt topo and editor-core for the head and the parent (one attempt was killed for memory), then ran the rest of the slow set. All parent results come from a separate target directory.

## MAJOR

**M1. Five tests green on the parent are red at the head, unreported. DEMONSTRATED** (each run alone, `--exact`, both builds, ε 1e-9).

| Test | Head |
| --- | --- |
| sweep `reach_continuation::a_rod_continuing_a_fillet_is_covered_by_the_glued_line_touch` | panics at `reach_continuation.rs:1146`, "some tangent edge implies a line touch" |
| sweep `a_sweep_keeps_the_frame_it_is_handed::a_revolves_latitude_identity_is_symbolic_without_a_registration` | full washer's decision counts are (309, 654), pinned (291, 590) |
| editor-core `revalue_corpus::revalue_plate_param` | 3867 margins re-valued, under the floor of 3938: "the row compares less than it did" |
| editor-core `revalue_corpus::revalue_plate_param_apart_to_its_parting` | [3573, 6434, 2418, 2562], pinned [3985, 7298, 2522, 2648] |
| editor-core `revalue_corpus::revalue_boss_union_apart_to_its_parting` | [2454, 3542, 2928, 4675], pinned [2523, 3926, 2970, 4696] |

- The first is a finding on claim 7. The test's helper `tangent_edge_faces` (`reach_continuation.rs:1009`) finds tangent edges by the stored variant `TangentIntersection`. A swept strut now stores an `Intersection` row, so the helper finds none and the test checks nothing. `work/tang/the-strut-cover-on-cylinder-pairs.md:211` says that this test guards the cover. The reader is on neither of the PR body's lists.
- The other four are pinned counts. They may only need new numbers, but the `revalue` floors exist to stop a silent loss of comparisons, and about 12% of `plate_param`'s paired checks are gone. I did not find out which decisions they were.
- The PR's Verification table ran the slow set only for a filter of 1669 tests and for `step-import`. It says that its four reds are red on main, and nothing says that the rest of the slow set was not run.
- Same class, still green but vacuous: `review_m5_pr9_inband_at_rest.rs:71`, `intrinsic_edges(&body) > 0`, can no longer be true for a swept strut. Its marks half stands.

**M2. Most bodies with an undecided joint cannot be joined to a body that shares the joint. DEMONSTRATED; claim 8.** I ran the unit's own scan at turns 0 and 0.7. "Open" means that the joint's class is undecided. Figures are refused / tried.

| Operation | 1e-9 decided | 1e-9 open | 1e-6 decided | 1e-6 open | 1.37e-12 decided | 1.37e-12 open |
| --- | --- | --- | --- | --- | --- | --- |
| extrude | 0/381 | 0/27 | 0/154 | 0/36 | 0/382 | 0/49 |
| cut across, halves united | 7/381 | **17/27** | 7/154 | **22/36** | 9/382 | **25/49** |
| copy stacked on top, united | 4/381 | **17/27** | 1/154 | **22/36** | 3/382 | **25/49** |
| copy overlapping by half (∪, ∖) | 270/381 | 27/27 | 114/154 | 36/36 | 341/382 | 49/49 |
| shell 0.002 | 173/381 | 27/27 | 44/154 | 36/36 | 293/382 | 49/49 |
| STEP round trip | 21/381 | 1/27 | 0/154 | 0/36 | 236/382 | 4/49 |

- Operand order changes nothing. Over the full scan in the unit's own test harness, cutting across and rejoining refuses 58 of 803 at 1e-9, 53 of 370 at 1e-6 and 62 of 868 at 1.37e-12.
- Example: `Sketch { l: 0.05, r: 1.0, s: 0.3, turn: 0.3 }` at quantum 1e-9 gives `Escalated { decision: Coincidence(SectorSide, Moot), predicate: EntersRead::Enters }`, margin −1.598e-9.
- It is not a regression: on the parent these bodies refuse `SliverJoin` at the extrude (29 of them at 1e-9), the decided counts are near-identical, and STEP trips improve from 236/379 refused to 21/381. All of these are typed refusals, not wrong bodies.
- What is wrong is the record. The PR body says that every valid sketch of the scan "is cut, joined and re-validated beside the joint", and the row says the same. That holds for a body *beside* the joint, not for one that *shares* it. Neither "What still refuses" nor the row's "What is left" names this refusal, and I found no open tracker row that does.

**M3. The carrier join is live and nothing pins it. DEMONSTRATED.**
- `a_joint_cut_across_and_joined_again_is_one_edge` (`a_joint_typed_a_hair_off_tangent_builds.rs`, near 397) says in its doc that the join reads the edges "off their carriers where the walls do not say that they cross". Its one sketch reads a decided concave crease at every ε: margin −5.98e-5 at 1e-9 and 1e-6, and −4.87e-9 at 1.37e-12. It never reaches the undecided path.
- With `edge_join::joinable`'s undecided fallback made to return `Ok(None)`, 237 selected sweep tests, 182 topo unit tests and 163 topo integration tests give the same result as without the change. In my scan the same mutant turns the open joints that rejoin whole from 10 of 10 to 0 of 10.
- Same class: every fast test built on `one(tol)` (worked beside, either operand order, embedded) sees only a decided crease. The slow `every_*` tests cover the scan, but none cuts across and rejoins.
- Two more mutants survive the same sets and 38 editor-core elbow and joint tests: `edge_at_rest` ignoring `WedgeWalk::changes`, and `describe_edges`' row closure without `edge_faces_run_on`. The second is the guard that claim 5 rests on. Dropping the `continue` for a stored row is caught.

## MINOR

**m1. Docs that still state the retired rule. BY INSPECTION; claim 9.**
- `crates/geom-brep/src/certify.rs:23`, `:292` and `:3318`: `Intersection` needs a definite crossing at interior samples. No exception is given for a line between two planes.
- `crates/topo/src/validate.rs:7424` and `:7437`: check 4 classifies "**definitely** — transverse corner or smooth seam, never sliver", and escalated edges "report only their `SliverDihedral`".
- `validate.rs:1112`: `Unmarked` is "mixed samples, or an escalation already reported as its own error". An `Open` edge is `Unmarked` with no error at all.
- `crates/sweep/src/swept.rs` near 1990: a cap rim is a crease's `Intersection` or a smooth rim, with no third case.
- `crates/sweep/src/revolve/mod.rs:113`: only "definitely-transverse latitude rims" upgrade to `Intersection`.
- `crates/sweep/src/extrude.rs:431`: `SliverJoin` does not say that it now needs normals not read to agree. The revolve twin is the same.
- Tests: `tier3_tests.rs` near 1811 ("coincident planes would fail transversality"), `tangent_cover_on_cylinder_pairs.rs:8`, `a_join_on_one_description_records_nothing.rs:6`.

**m2. Export still refuses some decided shallow joints. DEMONSTRATED.** 21 of 381 at 1e-9 and 236 of 382 at least ε (`VertexBuilt`). It looks like the open row `work/importgate/an-extruded-prism-folded-just-past-the-band-does-not-re-import.md`. The PR does not say that the scan meets it.

## NOTE

- **n1.** `crates/topo/src/replace_face.rs:4077` (`derive_edge`) still takes a stored `TangentIntersection` to mean a tangent section, where the PR cured only `plan_edge`. A swept tangent strut therefore refuses a face move as `MovedEdgeOffRegion { TangentDihedral }`. One geometry has two refusals according to its stored form. Measured on a stadium, no wrong body.
- **n2.** `WedgeWalk::changes` returns `false` when its stations cannot be read, so it fails open beside `runs_on`, which fails closed. I found no input that uses this. By inspection.
- **n3.** Near spline walls `runs_on` said no on 1297 fuzzed pairs whose normals do agree. That is fail-closed, so those edges still refuse. There was no false yes. Demonstrated.

## Claim by claim

1. **Held.** 2001 dense samples along every undecided edge of the bodies in three scans: no opposed normals. Fuzzed spline and ellipse walls: 3458 yes answers, none false.
2. **Held as far as tried.** Embedding passed on 36 extrudes and 72 revolves. My sketches whose arc comes back near its own joint are refused at the profile, so I did not reach a true self-contact beside an open edge.
3. **Held.** Facets tilted 3e-10 to 1e-5, made by split, subtract, union and polygon: each was merged, refused, or a right body that embeds and round-trips.
4. **Held, unpinned.** Rejoined bodies had the whole body's edge count, and no real corner was merged. See M3.
5. **Held in tried cases, unpinned.** Stacked, rejoined and overlapped bodies refuse or are right. By inspection, the row needs an existing curve, two surfaces and `edge_faces_run_on`, and a mixed reading still refuses.
6. **Held by inspection only.** A wrong branch would have to lie on both walls within ε while its vertices are read against the build. I built no such file.
7. **Falsified** by the test-side reader in M1, with n1 in source. I read `mirror`, `one_record`, `mint`, `split`, `finish` and `straight_edge` on the "right as they are" list and agree. I did not fully check `combine`, `transform`, `ring_path`, `offset_restate`, `chord_join`, `surgery` or `loft`.
8. **Builds, validates, is cut and revolves: held at all three ε. Joined: falsified** where the bodies share the joint (M2). **Exported: mostly** (m2).
9. **Falsified** by m1 and by the joining claim in M2. Closed rows name real tests, and the rest of the `work/` diff reads honestly.

## Deviations from the row's steps

- Reported by the PR: the narrowed rows, and imported rulings kept clear of an apex.
- Unreported: the shared-joint refusals (M2), the five red tests and the unrun part of the slow set (M1), the export refusals (m2).

## Style

Questions exercised: Q1, Q4, Q7.

- **S1 (matters most). Q4, m1's list, sure.** The statement of check 4 is the contract that a reader looks up, and it says the opposite of the code. The same retired sentence survives in at least nine places in four crates, so this is a class and not one stale line.
- **S2 (matters). Q7, `crates/sweep/src/swept.rs:1261-1328` (`rest_by_wedge`), likely.** One function carries a `planes` flag, calls `edge_faces_run_on` in two places and `rest_shared_row` in three, and counts detached and superseded stations on the side. The unit's rule is one sentence, but which branch applies it to a given edge has to be worked out by tracing.
- **S3 (matters). Q1, `crates/topo/src/boolean/edge_join.rs` (`joinable`), likely.** Five booleans (`on_carrier`, `of_carrier`, `crossing`, `by_carrier`, `both_cross`) make a lattice in which few combinations are legal, and nothing says which. The branch in M3 is one corner of it, which may be why its test misses it.
- **S4. Q1, `crates/geom-brep/src/edge_wedge.rs` (`agrees_over`, `agreement_at`, `runs_on`), likely.** They repeat the halving walk of `covers` and `carry` with a different leaf question. Two walks over the same stations can drift apart, and n2 is already a difference in how they fail.
- **S5. Q1, tangency predicates, unsure.** `states_or_reads_tangent` and `loop_joints::wedge_of` both answer whether an edge is tangent, by different routes. A caller has no stated reason to choose one. The PR's own fix for a drawn cusp's loop joint was in this area.
- **S6. Q1, `row_on_its_walls`, unsure.** It is called separately at three attach doors, so a fourth door could omit it unnoticed.
- **S7. Q4, unwrapped comments, sure, small.** Lines re-worded mid-paragraph were left ragged in `row_contact.rs`, the geom-brep README's C2 paragraph, the `describe_edges` doc and the `mixed_recourse` doc.

## Rubric

- **Idiom and structure: 3.** The rule sits in one place in geom-brep and refusals stay typed, but its callers are hard to follow (S2, S3).
- **Test quality: 2.** The slow scans are strong and the edited refusal pins became real body and mark pins. But the join's named test misses its path, two guards have no test, and one guard test went red (M1, M3).
- **Doc and comment honesty: 2.** The new text is accurate. The contract docs keep the retired rule (m1), and the PR body overclaims joining and the slow set.

## What I ran

- Probes at ε 1e-9, 1e-6 and 1.37e-12: joint scans over extrude, revolve, cut, join, shell, overlap and STEP; opposed-normal sampling; tilted facets; fuzzed walls; moved faces. The parent was compared at 1e-9 only.
- Sweep at 1e-9: the 97 modules that read descriptions, marks or refusals, then the 1191 slow tests not yet run, each alone.
- Topo and editor-core slow sets at 1e-9: 255 and 533 topo tests, 1074 editor-core tests. Each sweep, topo and editor-core red was rerun alone on the parent. All but M1's five are red there too, except `a_bend_decides_at_sym_at_a_micron`, which failed once under load and passes alone at the head.
- Four mutants, against the selected sets named in M3, not against every test.

**Not reached:** the slow set at 1e-6 and least ε; 14 slow tests that passed my 500 s limit at the head (7 sweep, 3 topo, 4 editor-core) and were not run on the parent; `combine` and the other readers listed under claim 7; an adversarial STEP file for claim 6; clippy and the gate scripts. I saw no sign of another review of this unit.
