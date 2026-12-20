# Review of PR 9629 (`embed/share-nothing-parts` @ 7ed4e2f4d9, base faae27bf1b) — full review, share-nothing lane

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The window rule held against every probe I ran (no face point outside its window, no crossing read Embedded). The fixes are to tests, the PR body and the tracker rows. I did not read hosted CI; the verdict is conditional on it and that check is yours.

Probe branch: `embed/share-nothing-review-63820d` (95e000838c), `probes/share-nothing-review/` holds the scripts and every probe's output. No PR opened.

## Claims

1. **Topology argument sound as applied — HELD** (by inspection, plus probes 2–3).
   - `closes` is `Lift::closes_in_chart` = winding zero in both channels (`pcurves/lift.rs:409`), so a loop that returns by the period is `false`.
   - "A face is bounded" is tier 3's (`one_region.rs:41-46`: check 6, `CurvedSenseInverted`). The function itself takes any `Body`. See Style 2.
   - A one-loop full-turn band (rim, seam, rim, seam) closes, and its lifted span is a turn, so `finish` gives the whole turn. Seam-crossing loops are lifted (measured: window `(-0.403, 0.379)`).
   - Only `u` comes from this path. `v` is the boundary cover along the axis (`clearance.rs:5570`), unchanged.
   - Curved images: `step` abandons any non-Harmonic image (`cover.rs:1560`), and a Harmonic image's box is closed-form over its span. A plane section of a cylinder has azimuth linear in its parameter, so I found no stored image that bulges in `u` past its ends; not built as a probe.
2. **No face cut short — HELD, DEMONSTRATED.**
   - topo probe `rsn_probe_a_cylinder_window_holds_a_face_with_a_curved_rim`: `cyl_wall_sheet_tilted` patches (ellipse bottom rim), 3 frames (upright, tilted 0.9, axis ⟂ z at r = 0.05), 9 spans (seam-crossing, ending at the turn, `2π − 1e-6`, `1e-5`), tilts 0, ±0.3, ±2, three sense modes, f64 and Interval: 810 cases, 648 with a curved image, all narrow, 0 of 258×34 samples per case outside its window.
   - sweep probe, booleans: boss ∩ oblique bar and boss ∖ bar, two boss charts, as built and moved by a skew rigid motion. Every boundary point of the carrier (point-in-solid oracle, ±1e-7 m) lies in a window: 0 missed.
   - Fillet body: the ruling `21v1` and 6 stations of the ellipse lie in the window, both poses.
3. **A crossing is never Embedded — HELD, DEMONSTRATED (f64 only).**
   - Ruling `21v1`: bricks centred 0.05 … 3e-8 rad inside, at 0, and 1e-4, 4e-4, 2e-6 rad past while still reaching the face (h = 5e-5 and 5e-7): 30/30 Crosses, two poses.
   - Ellipse `8v3`, trim placed exactly (inside the other fillet's cylinder), on `9v1` and `12v1`, 6 stations down to a 1.8° crossing angle, 1e-3 … 3e-9 m inside and 2e-7 past: 264/264 Crosses, two poses.
   - Boolean faces: 68/68 Crosses at middles and 1e-3 … 2e-6 m inside each trim, two poses.
   - **Not run: the Interval scalar** for any crossing probe.
   - My first generic probe flagged 28 "Embedded". They are my oracle's error, not the PR's: at a tangent ruling the offset oracle reads the carrier as boundary until its sagitta passes 1e-7 m, so it bisected a "trim" 1.34e-4 m past the ruling. Those bricks do not reach the face. Left recorded, unasserted, in `fillet.txt`.
4. **Pins cannot pass empty — PARTLY FALSIFIED.** Mutants over 114 rows (topo `window|cover::`, all `band_turn_overrun_fillet_model`), red rows by name:
   - `old` (branch removed): `the_box_corner_leaning_square_reads_its_straight_angle_corner_at_order_two` only, with `Budget { Depth 40, 6v1, 9v1 }`. The brick row stays green, as the PR says.
   - Cut 0.1 rad at the high end (the author's mutant): the brick row, plus topo `seated_windows::a_cylinder_window_holds_its_face_and_ends_where_it_does_across_the_seam`.
   - **Cut 0.04, 1e-3, 1e-6 rad at that end, and any cut at the low end: the brick row stays green** (MINOR 2). The topo seated row catches all of them.
   - `noslack` (slack negated): 8 topo rows (the seated cylinder, torus and sheet rows, `chart_window_slack_rows`, `face_support_rows`, `boxes::…widened_by_the_band…`). No fillet row.
   - `allkinds`: 3 topo rows (`a_sheet_windows_side_reads_alike_reverted`, `a_torus_window_is_its_loops_rectangle_on_the_bounded_side_alone`, `a_torus_windows_side_reads_alike_reverted_and_across_the_seam`).
   - `noclose`, and `noclose-deep` (closes forced true through the fold): **survive all 114**. Equivalent on a cylinder: the fold's `close_loop` repeats the test, and a winding loop spans a turn anyway.
   - Re-baselined row: red under the base behaviour by name, yes. It asserts the whole body Embedded at **f64 in both fillet orders**, not at both scalars.
5. **Who else reads it — HELD, with a correction to the PR body.**
   - `bounded_side_loops` has two callers. `chart_boundary` never reaches it on a cylinder: its one production caller passes `ChartRow::U` for a cylinder (`boolean/mod.rs:9400`), and `across_u` short-circuits.
   - `bounded_chart_window` has one caller, `window_of`.
   - `window_of`'s readers are more than the walk: `min_separation` (`clearance.rs:4480`) and editor-core's clearance (`editor-core/src/clearance.rs:1646`, `eval/wire.rs:3528`) read the same windows. A superset window keeps them sound; the PR body does not name them (NOTE).
6. **Nothing refuses, nothing slower — HELD on what I ran.**
   - Fast sets (`--profile ci -p topo -p sweep`, gate env): 8470 repo rows pass at the head, and the same 8470 pass with the branch switched off. The PR says 8471; I did not chase the one.
   - Seven slow-set rows on cylinder bodies pass at the head, among them `an_l_plates_filleted_run_is_embedded_in_every_pose`, `every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`, `a_bar_tangent_to_a_pipe…at_f64`, the revolved notch at both scalars.
   - Timing alone, 3 runs, gate env, this box: brick row **0.10–0.11 s** (PR: 0.86 s); re-baselined row **1.02–1.12 s** (PR: 0.34 s), 1.45–1.51 s failing under the base behaviour (PR: 1.9 s). I could not reproduce either of the PR's figures.
   - **The dispatch's premise is wrong here**: see MINOR 1.
7. **Not-covered claims — HELD.** `ChartChannels::of` has no cone arm (`cover.rs:1766`), and `window_of`'s cone arm takes `full_turn()` unconditionally (`clearance.rs:5592`). The hollows row passes at the head (139 s here), so its `Pairs` refusal is unchanged.
8. **Filings — two fixes** (MINOR 3, 4).

## Findings

- **MINOR 1 (doc or claim; test gap).** `.config/nextest.toml:1794` is inside `default-filter = not (…)`: the slow set, excluded from the per-PR gate. The PR body's "added to the ci filter" reads as the opposite. Both of this PR's pins (the fix pin and the soundness pin) run nightly, or per-PR only when their file is edited. Measured: switching the branch off turns no fast-set row red. On this box the brick row costs 0.10 s, under the 0.25 s bar that puts a row in the slow set.
- **MINOR 2 (test gap).** The brick row's doc says "Red if the window leaves out a sliver of `9v1` by its ruling". Measured: it goes red only for a cut wider than its 0.05 rad offset, at one of the face's two rulings. No row in the suite holds a curved-image cylinder face's points against its window; the seated topo row uses straight patches. My topo probe does (2.7 s, both scalars), if you want it as a row.
- **MINOR 3 (tracker).** The new spindle row has no `priority` and no `cost` (`work/README.md`, "Every row should carry a band"). Lint passes with it unbanded.
- **MINOR 4 (tracker).** The unit's row stays `parked` on `the-embedding-question-levers…` with its title saying the walk cannot part the pair, while its new section says the cause was the window and the witness now passes. Neither the row nor the PR says whether it closes, or what still waits. Its "741 now read Violated (the parts read Sliver)" names no instrument or sha, unlike every earlier section, and does not say what main reads for those pairs.
- **NOTE 1.** PR body timings (0.86 s, 0.34 s, 1.9 s) not reproduced; mine are above.
- **NOTE 2.** PR body's "only `window_of`'s u" omits `min_separation` and editor-core's clearance as readers.

No MAJOR to mark DEMONSTRATED or BY-INSPECTION.

## Style

Exercised: Q1 (prose and constants greps over `cover.rs` and the test file), Q2, Q3 (by mutants), Q4 (grep for the old premise), Q5, Q7. Q6: the PR lists no deviations. Q8 only in part: I read `cover.rs` 1340–2250 of 3102 lines, not the whole file.

1. `crates/topo/src/cover.rs:1386-1392` — the type doc still says the two doors "read the loop's signed chart area against the face's sense and give the complement no window". On a cylinder no area and no sense is read now. The doc rotted; the code is what the PR intends. `sure`
2. `cover.rs:1927-1930` — "a face, which is bounded" is asserted at the site with no pointer to who holds it. It is tier 3's check 6, and the function takes any `Body`. Measured: `cyl_wall_sheet_tilted`'s wall as `mef` leaves it, which its own fixture doc calls the complement's encoding, gets the patch's window at the head. An invariant the comment leans on and nothing at this door enforces. `likely`
3. `cover.rs:1944-1949` against `cover.rs:1742` — `ChartChannels::of` is documented as "the one carrier match of the window". This is a second match on the carrier's kind in the window's path. `sure`
4. `cover.rs:1907-1914` — the function's opening still defines the bounded side by the area's sign against the sense, then the cylinder paragraph sets that aside. The branch reads as a special case ahead of the general path, not as one rule per kind. `likely`
5. `cover.rs:1941`, `1577`, `2102` — "the loop closes" is tested in three places (here, the fold's `close_loop`, `chart_boundary`'s `winds`). The two mutants that drop it here survive every row. Not new, but the new paragraph rests on it. `likely`
6. `cover.rs:2110` — `chart_boundary` takes the hull for a cylinder by `across_u`, and `bounded_side_loops` now gives a cylinder its own answer too: two homes for "a cylinder's boundary bounds it". `unsure`
7. `crates/sweep/tests/band_turn_overrun_fillet_model.rs:605-614` — the new row is the third copy in the file of the leaning square's build and its budgets (also 493, 548-554). `sure`
8. Same file, 625-636 — faces and edges found by `format!("{k:?}").contains(…)` through a new `key` closure, beside the row above's `named` closure doing the same. `sure`
9. Same file, 600-602 — "Red if the window leaves out a sliver" promises more than the row can see (MINOR 2). `sure`
10. Same file, 649 — the face's side of the ruling is read off world `z`, so the row holds in the as-built pose only. `unsure`
11. Same file, 599 — one doc line runs to about 110 columns where two sentences were joined. `sure`
12. `.config/nextest.toml:1794` — the slow set carries a comment with each entry's measured cost; this entry got none. `likely`
13. `work/embedwalk/a-cone-faces-walk-window-is-its-whole-turn.md` and the two sibling sections restate the cylinder argument three times across rows, each with the file path. If the rule moves, three rows go stale. `unsure`

Class note: items 1 and 2 are one class, prose that cites the area reading or the bounded-side premise. I grepped `crates/topo/src` for it; `validate.rs:1613` and `:9245` speak of check 6's own area reading and are not stale. I did not grep `docs/` or `work/` for it.

## Spec deviations

- Reported by the author: none.
- Not reported: the slow-set placement described as "the ci filter" (MINOR 1); the re-baselined row at one scalar.
- Mine: crossing probes at f64 only. Fast sets and timings ran on my instrumented build with the switches unset, which is the head's code plus one `OnceLock` read per call, not a pristine build.

## Rubric

- Idiom and structure: 3 — a six-line change that is right, placed as a kind match ahead of the general path.
- Test quality: 3 — both pins bite on the author's mutant and the base behaviour, but both sit in the slow set and the brick row sees only cuts past 0.05 rad at one ruling.
- Doc and comment honesty: 3 — the site's argument is checkable, but the type doc is now stale, the boundedness premise is unattributed, and the PR body's filter and timing lines did not match what I measured.

## Executed and read

- Executed: one gate-profile build (the `test` job's env, `CARGO_BUILD_JOBS=3`) plus probe rebuilds; five probes of mine; 13 mutant runs over 114 rows; the fast sets twice (head, branch off); 7 slow-set rows; timings ×3.
- Read only: `lift.rs`, `one_region.rs`, the boolean's `chart_first_exit`, the tracker rows, DESIGN `[topology.tiers]`. `crates/topo/README.md` does not describe the walk's window.
- Not done: hosted CI; the 8-test class recount in the unit's row; the tour bodies.
- Wall clock: about 1 h by this box's clock.
