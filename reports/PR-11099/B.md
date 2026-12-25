Reviewer B review of PR 11099 at 9549517f4 — verdict: APPROVE-WITH-FIXES

No wrong proof found: across 137 random mated assemblies, none of the 133 face pairs the door proved came apart when every typed number and variable was moved independently. The fixes are three unpinned branches (3 of my 6 planted faults survive the PR's rows) and one wrong sentence in the P1 row. Probes: branch `review/11099-B`, `crates/editor-core/tests/review_11099_B.rs` (commit feac7a96a).

## Findings

1. **MINOR, DEMONSTRATED, sure — a cylinder's direction against the pivot's axis is pinned by no row.** `coincide/mated.rs` `about` (the `sines(dir, axis)` Zeros). With those Zeros dropped, all 12 rows of `flag_and_pivot_structural.rs` pass. The PR's fault list has "a cylinder's offset from the pivot's axis dropped"; the direction is the other half. A bore whose axis crosses the pivot's at the carrier's origin but leans off it would then be called coaxial.
2. **MINOR, DEMONSTRATED, sure — the `maps` half of "written alike" is pinned by no row.** `coincide/stated.rs` `mated`, `w.spelled == here.spelled &amp;&amp; w.key.at.maps == here.key.at.maps`. With the maps comparison dropped (so one flag written in two copies of one body becomes one pose) all 12 rows pass. `two_blocks_on_one_flag_are_one_wall` puts both copies on one edge, so it cannot tell. I did not build a scene where this fault proves a false pair; by reading it needs two copies on different flags whose walls coincide by numbers.
3. **MINOR, DEMONSTRATED, sure — `beside`'s `whole` guard is pinned by no row.** `mated.rs` `whole.then_some(source)?` (a pick of a copy, or a source that yields a family). Forced true, all 12 pass. No row seats a piece or a family member, though the function's doc names both as its `None` cases.
4. **MINOR, DEMONSTRATED, sure — the P1 row misnames the faces.** `work/atrest/one-rounded-corner-leaves-a-parts-flat-seat-undecided.md` says "five `CensusUndecidable` between the fillet's face and faces of the box". Run, all five name `FaceKey(7v1)`, the same face the `VertexOnFace` and `EdgeFaceOverlap` contacts name: the plate's flat **top**, against five of the box's six faces. The fillet's own face is in none.
5. **NOTE, by inspection, likely — which test loses the seat.** `crates/topo/src/census.rs:14015`: `if a.planar &amp;&amp; b.planar &amp;&amp; a.line_bounded &amp;&amp; b.line_bounded { continue; // the exact sweeps' pair }`. The plate's top has an arc in its boundary, so it is not `line_bounded`; the pair is not the exact sweeps' and falls to the reach-box backstop, which cannot part two faces that touch, and reports `CurvedWithinReach` (:14126), worded "a curved face", for a flat one. I did not step through the exact sweep's own premise (near :3060).
6. **NOTE, DEMONSTRATED, sure — the rounded-corner result does not depend on the turn or the radius.** Same 14 findings with the plate unturned and with a fillet of 0.05. Square corner: 2 rows, silent. This adds evidence for P1: no placement avoids it.
7. **NOTE, sure — no hosted run has tested this change.** PR head dd7937760 is a draft: `gate ok` is success with lint, tests and the slow set all `skipped`. The verification is the author's local run, made before main was merged in. I re-ran only the 12 new rows at 9549517f4 (pass, default ε).
8. **NOTE, by inspection, likely — the row's third "Owed" item is not what was built, and the PR does not say so.** The row owes "a flag cut from two planes states those two planes". `pose_at` states the plane that is cut; the cutting plane fixes only the line and is stated nowhere. That is the sound choice (two cut flags mated do not make their cutting planes one), and the fence row proves that wall by the replay. It should be reported as a deviation.
9. **NOTE, by inspection, sure — the text says "contains the flag's line"; the code proves more.** `mated.rs` `plane` asks only `n·u = 0` (parallel to the line) plus equal lean and equal `off`, so tops and backs at one distance are proven too (`two_blocks…` counts them). Sound, since a slide keeps all three. The PR table, the DESIGN sentence ("through the edge") and the brief's claim 1 are narrower than the code.

## Claims

1. **Held.** By algebra: with `n·u = 0`, the leans along `v`, `w` and `n·(o − foot)` fix the plane up to a slide; same for a pivot with `n × dir = 0`. Fuzz agrees.
2. **Held, as far as run.** Fuzz had nested copies (a copy of a turned copy as target), two copies of one body, a part mated to two others, chains of up to four, targets read in the copy or in the source body. Not run: picks, family members, mirrors, parts of other documents.
3. **Held.** `FlagLine::flipped` negates `u` and `w`, keeps `v` (pose.rs:230), which is what `leans` encodes. Fuzz flipped either side, both, and inside cuts; planted fault "swap which lean turns" reds 8 rows; "pivot's lean not turned" reds 3.
4. **Held, as far as run.** No `unreachable!` in 137 built scenes plus 30 refused, flag and pivot mates in chains with random flips and senses. **Loops not fuzzed**: my generator mates only to earlier copies.
5. **Held, by inspection, likely.** `spelled` compares the body's variable and names, refuses indexed reads; one variable and one name is one cell in one evaluation. See finding 2 for the unpinned half.
6. **Held.** 137 scenes (4 lanes; 8 again at ε = 1e-6 and 1.37e-12): 356 rows, 133 proven, all 133 still one plane or one axis after moving every number by ±0.003 to 0.01. The oracle has teeth: 77 unproven rows parted. 105 unproven rows still held when moved (incompleteness, mostly `Budget` and two copies of one body), which is the safe direction.
7. **Held**, on the PR's own rows (re-run green) and the fuzz's typed-90/quarter/shared-variable corners and typed radii. I wrote no separate row for each.
8. **Right, and no ratified decision changes.** The DESIGN diff re-wraps one sentence and re-points a *Not yet*. Reading the walls off the replay is what "no operation describes its outputs a second time" asks; `mated.rs` writes a comparison, not a fact about an extrude. One nuance: the clause lists the wall under the first rung and the code reports it as `MarginIdentity`. See finding 9 for where the code is wider than the sentence.
9. **Partly checked.** By inspection, likely: for a document with no flag or pivot mate the new paths are dead (`held_on` filter; `Copying::Own` re-keying only touches `Origin::Pose` read off a placement's output), except `by_its_copies` now replays `cells_read` (adds a traced heading's sweep and profile) instead of `cells_of`. **The before/after census on the corpus was not done**: `census_the_door_over_the_corpus` took 627 s at head in debug and I did not build the base.
10. **Partly fell**: findings 1 to 3. My six faults: lean-turn swapped (8 red), pivot lean not turned (3 red), second cylinder not read (1 red); cylinder direction, maps in `spelled`, `whole` all survive.
11. **True but for finding 4**; reproduced, 14 findings, see 5 and 6. P1 looks right. `a-flag-or-pivot-mate-across-a-part-cut-records-no-crossing` (P2, by reading) describes a silent gap rather than a loud one; I did not run it, and would ask whether P2 is enough (unsure). The other two rows I read and did not run.

## Style
Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7. Not Q4 or Q8 beyond the touched files. Most important first.

- **Q3, sure.** `flag_and_pivot_structural.rs`, `a_part_split_or_rounded_later…`: `assert_eq!(rows, [FLUSH], "a rounded corner")` and `[SEAT, FLUSH_BY_VALUE]` "on the section's edge" pin two filed defects as the expected answer. Fixing either row turns this test red; neither row says so.
- **Q6, likely.** PR body: "`pose_at`'s `Cut` arm … needs its own case" for `msolve/cut-pivot-and-frame`. It is disclosed and has no tracker row. `pose_at` and `spelled` both end in wildcard arms, so a new `PoseDef` compiles into the wrong reading silently. Class: every wildcard `match` on `PoseDef` in `coincide/`.
- **Q7, likely.** `mated.rs` `against`: `a.leans.into_iter().zip(b.leans)` takes `turns` from `a` and discards `b`'s; a flag has two leans and a pivot one, so a mixed pair would truncate silently. Only the class being of one kind prevents it; nothing in the types does.
- **Q1, unsure.** A pivot's coaxiality now has two routes: the `Axis` role stated in `stated.rs` (`axes_one`, `Reading.axis`) and `mated::about` in the replay (`stated_axis`). I could not tell which cases each alone covers.
- **Q5, unsure.** `mated.rs` header: "No copy's placement is read." For a pose read off a copy's own output, `pose_beside` evaluates the pose in the world and reads it into the body's frame, so the placement is evaluated and undone. True of the result, not of the computation.
- **Q7, sure.** `stated.rs` `reverses` builds a `RoleRead` on `VarId::WORLD` only to call `flip_reverses`.
- **Q7, sure.** `flag_and_pivot_mates.rs`: every `#[test] fn` became `pub(crate)` along with the helpers.
- **Q7, unsure.** `mated::of` runs `held_on` (bundle, `side`, construction walks) per row; cost grows as rows × mates.
- **Q2, sure.** `.config/nextest.toml`: all 12 rows are slow-set (two at 26 to 27 s), so after merge only the nightly runs them.

## Ratings
- Idiom and structure: **4** — one small module with a clear invariant; wildcard arms and the zip are the weak spots.
- Test quality: **3** — rows read as a user writes them and the fault discipline is real, but 3 of 6 fresh faults survive and two assertions pin defects.
- Honesty of docs and comments: **4** — limits stated plainly; "contains the line", the P1 row's face and the unreported Owed deviation are the lapses.

## Deviations from the row
Reported by the PR: the bolt is quiet in a union and not at rest; the rounded corner; corners on the mated edge. Not reported: finding 8 (the cutting plane is not stated), finding 9 (planes parallel to the line, not only through it).

## What I ran, and did not
Ran, at 9549517f4, debug build: the fuzz above (default ε, and 8 scenes each at 1e-6 and 1.37e-12); the 12 structural rows as control and under six faults (runtime switch, reverted, not committed); the rounded-corner probe in four variants; the corpus census at head only.
Not checked: base-vs-head census (claim 9); mate loops (claim 4); picks, families, mirrors, instanced parts in the fuzz (claim 2); pivots off cones and tori; the fast set, clippy, the viewer, Python, demos, wasm; the two rows filed "by reading".

Brief corrections: none of substance. Claim 1's "contains the flag's line" is narrower than the code (finding 9). 
Reviewer B, PR 11099 — a correction to my report's fuzz counts. I double-counted seeds that an early short run and the long run shared. The verdict and every finding stand; only the numbers change.

Distinct seeds at the default ε (four lanes): **114 scenes built, 27 refused, 393 rows, 123 proven, all 123 still one plane or one axis after every number moved; 0 wrong.** Of the unproven rows that could be measured, 80 parted when moved and 97 still held.

Replace in the report: "137 scenes / 133 proven / 356 rows / 77 parted / 105 held" with the line above, in the summary and in claims 4 and 6 (claim 4: 114 built plus 27 refused, no `unreachable!`).

The two other tolerances: 8 scenes of one lane each, 6 proven pairs each, 0 wrong. The two runs gave identical tallies, and I ran the test binary directly with `CAD_TOLERANCE_EPS` set, so I cannot confirm from the output that the variable took effect. 