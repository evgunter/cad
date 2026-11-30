# Second delta read: PR 7543 (`oneround/conic-pair-readers`), the merge of main and the last pass

You reviewed this unit on `6510faceec` and read its fix pass on `cc003c1b3c` (APPROVE-WITH-FIXES, no MAJOR, six MINOR). All six MINORs were taken and sent to the implementer as a last pass, V1 to V9. Before that pass finished, every session stopped for six days; main moved 441 commits meanwhile. The implementer has now merged main (`812374b83`) with conflicts that carried code in the unit's own readers, finished the pass, and added logic no review has read. Read it now, on the FROZEN head `5f1605d436` (whatever is pushed later). The base for every comparison is main at `812374b83`, which the head merges.

Hosted runs on that head, read at 23:49Z on 2026-11-30: no test job has concluded (one check concluded success, one is queued, two were skipped). Your own runs are the evidence.

The implementer's report is section B, verbatim. It is a set of claims, not findings.

## The claims to falsify, by execution where you can

E1. **The meet in `curve_pair::pose::nearer_by_belly`** (merge fix-up `7bf40da1dc`). The nearer extreme is now `Real::meet_readings(belly_along, min(hi, −lo))`: at a point scalar the belly alone, at an enclosure the intersection of the belly with the height's own reach. Its doc calls them "one real read two ways", and also says they part by the stored seam's departure from square, about `u·a`, and that the belly's enclosure is wide enough to hold that. Which real does each reading enclose? If they are two reals `u·a` apart, their meet encloses neither. Find a pose, in the session box and past it, at 1e-9 and 1e-12, where the meet is disjoint (a debug panic, "two readings of one real are disjoint"; poison in release) or where it excludes the value the decision is about, against an independent exact or high-precision reading. At 1e-12 and `a = 1e3`, `u·a` is 0.2ε. Say whether a decision can move on it.
E2. **The parallel gate** (`15e03ac7e`): `curve_face::pose::plane_conic` reads `height.extremes()` there and not the belly's. The report: read through the belly, the suspects' own+30 (a plane 30ε above the section's own, a true miss) moved right to refused in the box, 6 readings at 1e-9 and 24 at 1e-12; after the fix none remain. Re-take it. Then the other direction: is there a pose at that gate that main reads rightly through the belly and the head now reads wrongly or refuses?
E3. **What the merge did to main's readers.** In `curve_pair/pose.rs` main's `clear_all_round`, `extremes`, `Range::first_harmonic`, the tuple `band_arc` and `pose::height` are gone and the unit's readers replace their callers; main's belly is kept through one helper in `Over::of`, `Range::along` and `line_conic`; `curve_face/pose.rs` `plane_conic` keeps main's `Refused<T>` return, `graze_window` on an undecided belly and `Graze{turn:true}`. List every test main gained in that week that the merge edited, re-pinned or dropped, each with whether the reason given holds. Is anything main's work established there lost? Is the belly's logic in one home, or did the merge mint a second copy (the fix-mints-the-defect trap, a third time)?
E4. **`section_end_poses.rs`: main's `MAP_RESIDUAL` pin is said to be false on this head at 1e-12**, the pose refusing "in the general kernel-limitation branch". A pose main answers and the head refuses: is its geometry in the session box, which reading is true, and is this a class of valid bodies that newly refuses (that goes to the owner before the unit lands)?
E5. **The acceptance on the merged tree**: 0 wrong and 0 right-to-wrong in the box at both ε on the main ladder, the wall ladder and the suspects; the only in-box right-to-refused readings are the pre-merge groups (wall 22, F 13/51, G 1); the merge moved no in-box reading to wrong or refused. Reproduce the join against `812374b83`, then try poses of your own, as you did on `cc003c1b3c`.
E6. **V4's one moved reading** (circle door, `Interval`, `a = 1e3`, `θ = 1.0`, `γ = 90°`, the 20ε twin, at 1e-12): the base said apart at 20ε and at 0, a true meet, so the base was wrong at 0; the head refuses both; `geom_brep::analytic_edge_limbs` on that section is a `KernelLimit` at f64 and stalled at `Interval`, so "the count inside the limit is 0". Check each step.
E7. **The re-pins and counts**: `notched_wall` digests (same 28/72 positions and triangles, rim points moved at most 3.3e-16 m); mesh `route_rows`, four tilted-slab cells and the K-stream row's (one vertex by 2.2e-16 m, three to eight fan triangles turned, same 185 vertices, 366 triangles and volume); `KEPT_TORUS` 35 to 25; the REFUSING lists at 204 entries, +22 `IN_PLANE` said to be refused alike on main's tip, and +2 `UNREAD` small-ellipse Tangency at 1e-6. Are the two `UNREAD` right answers the head newly refuses?
E8. **The last pass, V1 to V9, and the mutants**: is each of your six MINORs disposed of as ruled (m1's rows able to go red on a refusal; m2's `level_on` centre; m3; m4's statement; m5; m6's three unpinned readings)? S1 to S3 survive with arguments; the S3 torus red is said to be main's class (5 of 50 fresh seeds red unmutated on the head, four named seeds red on main the same way). Re-plant a sample and check the seeds on `812374b83`.
E9. **The style lane** (`docs/prompts/reviewer-style-lane.md`, in full, by path): the doc on `nearer_by_belly` and on the parallel gate is longer than the code it defends; say whether the argument is true, not whether it is long.

Verdict on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT; findings MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION with `sure` / `likely` / `unsure`; a `## Style` section naming the questions you exercised; the three ratings (idiom and structure, test quality, doc and comment honesty, each 1 to 5 with one line of evidence); what you executed and what you only read.

## How to work

- Your own worktree at the frozen head, your own `CARGO_TARGET_DIR` outside it in every cargo call, a private scratch directory; nothing in a shared scratchpad.
- No helper agent on another model than your own; name any helper you use and what it did.
- Push at least hourly to `oneround/conic-pair-readers-review` (your report as `delta2-report.md` under `analysis/oneround/conic-pair-readers/`); never to the unit's branch. No Co-Authored-By or session trailer in your commits; the report names no model.
- Do not read the implementer's session, or anything but the PR's head, body and the report below.
- A long job that outlives a 600 s foreground call is launched `setsid`-detached and polled in the foreground; never end a turn with one running.
- Price a run before you start it: the report notes that some mesh budget rows and one slow `section_end_poses` row do not finish in tens of minutes on this head or on main. Do not wait on those; say what you left out.
- When done, send the orchestrator the verdict and the findings in one message.

---

# Section B: the implementer's final report, verbatim

ONEROUND implementer, PR 7543: final report.

HEAD 5f1605d43 (pushed). It merges main at 812374b83 (441 commits). Main has since moved to ace1ffb9f; I did not merge again. PR body updated.

CONFLICTS THAT CARRIED CODE (merge 0cf96ac46, fix-ups after it):
- curve_pair/pose.rs. Main's clear_all_round, extremes, Range::first_harmonic, tuple band_arc and pose::height are gone; my readers replace their callers (Height, Over, Range). Main's belly is kept, through one helper, nearer_by_belly, in Over::of, Range::along and line_conic.
- curve_face/pose.rs plane_conic. Main's Refused<T> return, graze_window on an undecided belly and Graze{turn:true}, with my Height readers.
- far_rows.rs (GERM's). Read through the merged readers.
- conic.rs. Both height_along and belly_along kept; belly_across kept, unused.
- section_end_poses.rs. Mine kept. Main's MAP_RESIDUAL pin is false on this head at 1e-12: the pose refuses in the general kernel-limitation branch. Mine passes at 1e-9 and 1e-12.
- torus_region KEPT_TORUS: main 35 → 25 here (plane door roots); the doc keeps both counts.
- Unions: exports, curve_face::rows, lever-fixtures (geom-brep 523, sweep 35, topo 325), slow set, two work rows.
- Census regenerated: on_carrier.rs 4 → 2. Every read main landed is already pinned under its own #[expect]; none is new.

HARMONIC DOOR:
- belly_along is read wherever the nearer extreme is: nearer_by_belly in the plane door's apart test and graze depth, Over::of and Range::along. It is met (meet_readings) with the height's own reach at an enclosure.
- Height keeps roots, crest, extent and the far extreme. Why: the nearer extreme is R−|D|, which cancels and which the belly reads to its own digits. R+|D|, the crest and the roots don't cancel.
- V3: the graze side is the sign of the FAR extreme, which the belly never replaces. That extreme stands at least R past the plane once the parallel gate has passed, so it cannot be in the band.
- One exception, found on the merged tree: the parallel gate reads Height's own extremes. With R in the zero band nothing cancels there. Also, Height crosses n into the stated plane, while the belly reads the stored seam as it lies. On a skew section the stored ellipse's far side stands about u·a off its stated plane.
  - Read through the belly, the suspects' own+30 (a plane 30ε above the section's own, a true miss) moved right→refused IN THE BOX: 6 readings at 1e-9, 24 at 1e-12, a ≥ 1e6. Main reads them right.
  - Fixed in 15e03ac7e. The own-plane row is back at 30ε. Re-taken: 0 such readings remain.

ACCEPTANCE (merged tree; base = main 812374b83 with the rows):
- 0 wrong and 0 right→wrong in the box, both ε, on the main ladder, the wall ladder and the suspects.
- The merge moved no in-box reading to wrong or refused.
- The only in-box right→refused readings are the pre-merge groups already on the P2 row, same counts: wall 22, F 13/51, G 1.

V4 (3):
- At 1e-12, fat sections at a ≤ 1e3, one reading moved: circle door, Interval, a = 1e3, θ = 1.0 (300 m), γ = 90°, the 20ε twin, on pose_basin.
- The base's Interval lane said apart at 20ε AND at 0 (a true meet), so the base was wrong at 0. The head refuses both. f64 is right on both trees.
- geom_brep::analytic_edge_limbs on that section's own plane and cone, over the pose's span at 1e-12: KernelLimit at f64 (cone, bound 2.15e-12) and Stalled at Interval. The same at every pose of a = 1e3 and 3e3 on that frame; only a ≤ 3e2 certifies, and nothing moved there.
- COUNT INSIDE THE LIMIT: 0. No body to build. Written on the P2 row.

V10: notched_wall re-baselined, the doc giving the old digests. Same 28/72 positions and triangles; rim points moved ≤ 3.3e-16 m.

NEW RE-PIN: mesh route_rows. The four x0 = 0.3 tilted-slab cells moved, plus the one the K-stream row carries. Against main with nothing else changed: one vertex by 2.2e-16 m each, and in three cells 3 to 8 fan triangles turned. Same 185 vertices, 366 triangles and volume. Old digests in the doc.

ROWS:
- far_graze_rows extended to the arc-held form: 0 wrong, 0 placed at 1e4/1e5/1e6, both forms.
- LoopArc::plane not converted by main: filed on CONIC (ring_path.rs about line 938).
- REFUSING lists re-taken: 204 entries.
  - +22 IN_PLANE: Interval coplanar_sub_side/pose_swing on the in-plane twins, which main's tip refuses alike.
  - +2 UNREAD: small-ellipse Tangency at 1e-6.

MUTANTS:
- S1: a seed only; off by the centre's rounding over b, far inside the basin the search refines.
- S2: c − p is P″ in ℝ; off by u relative.
- S3: Ellipse::unit_in_plane only. Its live caller (sweep end_face) holds centre-held ellipses; level_at reads the anchor itself; door_rows holds 1e-15 while S3 moves about u.
- The S3 torus red is main's class: 5 of 50 fresh seeds red unmutated on the head (0x9b868690eab7852d and 0x5c57bb708898455d at 1e-9; 0xba489b95a7ca0dea and 0x23d016785461d5aa at 1e-12). All four are red on main the same way (ring_torus_convention, the splice rows).
- With S3 planted, 0x9b868690eab7852d stays red and 0xec016531321eb444 stays green. The original run's seed was not kept.

WHAT RAN ON THIS TREE. ci-filter says TIER=all (analysis/join.py is an unclassed path):
- Lint steps one by one: fmt (fixed, then passes), both clippy lines plus census, ruff 0.16.1, run-gates, work lint, doc-gate, slow-set names: all pass.
- Rosters: pass.
- Differential over 5 crates: 1e-9 11090/11090; 1e-12 11089, with sweep's prism-corner row red as on main.
- mesh --features budget: lib 254 pass; tests/all passes after the route_rows re-pin, except 8 tests that did not finish in 50 min locally.
  - Those are 6 quadric_pair_sections rows, lift_probes and reach_probes, all spline-section bodies sampling in main's spline_incidence::refined (an O(n²) held-find). On main, two_rods_crossing did not finish in 15 min either.
- Python (wheel at opt-level 1): 999 tests, 1 failure, test_binding_census on Evaluation::parts_sym, from main's 1122b0402; not mine.
- My rows (87), topo graze/torus_region, goldens: pass at 1e-6/1e-9/1e-12, except the goldens at 1e-12, which are red on main identically (rim-fillet torus KernelLimit).

FOR THE ORCHESTRATOR:
- Because the diff edits section_end_poses.rs, the per-PR slow-set step will select a_torus_section_read_square_refuses_as_the_inputs_and_its_lever_builds. It did not finish in 24 min on this head nor in 50 on main (same refined loop). Its cost is main's, but this PR's CI will pay it.
