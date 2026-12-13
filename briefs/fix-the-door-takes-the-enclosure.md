# Fix brief: PR 9200, the door takes the enclosure; a corner's root is a crossing

Branch `scalar/the-door-takes-the-enclosure`, reviewed head `d46e362660`; your merge of 9147's fix pass is `661d52c24`. The review (SINGLE FULL) is **NOT-MERGEABLE-AS-IS**, with two MAJORs, both in item 2 (the corner). The door half (item 1) held under mutants. Its rows are on `scalar/review-door-takes-the-enclosure` @ `25279e426b`: three rows, all red at the head. Every finding below is taken. The review is appended verbatim after the list.

Read `docs/prompts/implementer-discipline.md` again before you start. Foreground rule: never arm waiters or background chains for your own builds or tests; launch any job that outlives a 600 s foreground call `setsid`-detached with output to a file, then poll it in the foreground.

**Order.** Item 1 needs a diagnosis and comes to me before you build it, because its cause may sit in 9147's composite, whose next pass changes the end reading. Do items 2 to 9 meanwhile.

## The list

1. **A transverse root a few ε inside the carrier's end is a root again** (finding 1, MAJOR, demonstrated).
   - `plane_spline_root` reads a window that touches a domain end as "the end's own reading" and answers `Short`. The composite leaves such a window whenever the root lies within about 11ε of an end.
   - The reviewer's unit sweep (segment `(-1,0,0)→(0,0,0)`, plane `x = −kε`, ε 1e-9): k = 1.5 to 10 moved from `At(root)` to `Short` or `Escalated(offset_vertex_agreement)`; k = 0.5 moved to `At(1.0)`. End to end, `twisted_loft(0.3)`'s cap offset inward by 0.5ε to 8ε refuses where the base built. At ε 1e-6 that is a 2 to 11 µm offset, an ordinary size.
   - **First, diagnose and send me** (send_message, then wait for my answer on this item only):
     - what the composite returns for each k: its window, its end readings, and why the end's sign is undecided there. A transverse crossing's residual at the end is about kε, well above rounding;
     - whether the end's sign is read against the band where "Float rounding" would read it against the rounding reach;
     - where the fix belongs: `plane_spline_root`'s reading of an end window, or the composite's end reading (9147's, which its next pass changes);
     - what you propose.
   - Port `review_a_root_a_few_eps_inside_the_carriers_end_is_a_root` (topo) and `review_a_twisted_lofts_cap_moves_inward_by_a_few_eps` (sweep).
2. **An edge lying in the moved plane is refused, not rooted at its end** (finding 2, MAJOR, demonstrated). A spline carrier's pose is always `Isolated`, so the `Lies → Unsupported` and `Tangent → Graze` arms never run. A carrier in the plane, or within the band everywhere, comes back as one whole-domain `Unsettled(Tangency)` window, and the end-window test answers `Short`.
   - Tell a window that covers the carrier (or reaches both ends) from an end window. Refuse it as base did: `Unsupported("the edge lies in the moved plane")`.
   - Read every other refusal window by what it is. Port `review_an_edge_lying_in_the_moved_plane_is_refused_not_rooted_at_its_end`.
   - Remove the two arms that cannot run, or make them reachable. Correct `plane_spline_root`'s doc to say which, and drop `Graze { sine: 0.0 }` stating a sine nothing measured.
3. **Pin the composite mint's `length()`** (finding 3, MINOR, demonstrated). Halving `Encloses::length` for `composite::Bracket` leaves every row green. Add a row that goes red under that mutant, for example one that bounds the reach from below by the bracket's arc length on a carrier whose speed is not 1. Re-run the halving mutant. Fix the corner row's `reach.along() < 1e-6·zero`: it gets easier to pass as the reach shrinks. Make it pin the reach from both sides.
4. **The corner decides for every candidate within the reach, now** (finding 4). Today the reach is 0 or one float step. Once 9147's shallow band bracket lands, it is about `2Kε/s`, at least 20ε, against `corner_apart`'s and `gap_within_eps`'s thresholds of ε to 2ε. 9147 merges before this PR, so the corner must not rely on the reach being small.
   - Read `corner_apart` and `gap_within_eps` with the admitted root's reach along: within where `gap + along` is within; past where `gap − along` is past; otherwise a straddle under `offset_vertex_agreement`.
   - PR 9203 (one foot on a carrier, stacked on this branch) wrote that shape as `replace_face::gap_within_eps_along` for the carrier foot. Write it once here, in a form 9203 can take when it merges this branch, and tell me its name. I will tell 9203's lane to drop its copy.
   - A row with a reach of several ε that straddles, built with the test enclosure door if the composite cannot produce one today.
5. **The roster cannot be evaded so easily** (finding 5, MINOR, demonstrated). `use geom_core::solved::Encloses as Holds; impl Holds for …` and an `impl $tr for $t` macro both pass `enclosure_mints`, and it reads only `crates/*/src`.
   - Read every Rust file in the workspace: `crates/*/{src,tests,benches,examples}`, `benches/`, `demos/`, `tools/`.
   - Refuse a renamed import of `Encloses`, and refuse an `impl` of it whose trait or type is a macro metavariable.
   - Add the reviewer's evasion as a row that must go red.
   - Say what the roster still cannot see.
6. **The level-row sibling** (finding 6, MINOR). `offset_derive.rs` near 1571–1607 still runs `boundary_section` and the `f64` `bisect`, and stores `LevelRow { at: v }` with no door. It is the solver this PR removed from `plane_spline_root`. Route it through the crossing door the way `plane_spline_root` now goes, if the shape is the same. If it is not, say why, and add it to the unit row's site list as owed. Add it to the sweep table either way.
7. **Kernel faults are not set aside as "decided"** (finding 7, MINOR).
   - `CornerVerdict::Unread { why }` can hold a `CrossWhy` whose `fault()` is `Some`, and `Unstored { why }` can hold `Desync` or the `UNHELD` kinds that topo's readers treat as invariant faults.
   - `step-import/src/build.rs` ~2549 counts both as `decided = true`, and `corner_of_root` passes over them on a derived section.
   - A fault fails loud at every reader: split the arms, or map the fault kinds out before the verdict is built.
8. **Doc, notes and the body.**
   - **Note 9:** an end's zero-length bracket (`Bracket::end(t)`, `over = (t, t)`, length 0) holds a root the walk proved only within the band's zero of the end by arc. `Encloses`'s doc says the enclosure holds the model's root. Make the end's enclosure state what was proved, so a reader gets that arc as its reach, or correct the trait's doc and say why a zero reach is right there. Say which in the body.
   - **Note 10:** round each `f64` length up (`next_up` or the outward bound), as `MeetingBox` does.
   - **Note 11:** say in the body that a candidate outside a bracket whose re-read straddles is now an escalation, not a kernel fault, and why that is right.
   - **Claim 9's correction:** `CornerVerdict::Ssi` was not dead; this PR removed its producer. A tangent touch now reads `Unread(Touch)`, and the user-facing text "the corner's section refused: …" is gone. Say so, and give the new arms worded text (`why.said()` or its like), not `{why:?}` Debug dumps.
   - Correct the "Measured" section's "No answer moved" and "as before", and add the blank line before "## Measured".
9. **Style.**
   - One fact in three shapes. `Held::along()` derives arc and parameters per mint in `T`; the three `Encloses` impls derive them again in `f64` with the same `over()` body copied three times; `Along::metres()` has no production caller left. Fold to one spelling and delete what is dead.
   - `roots::unadmitted` was the one home of the `Unadmitted` → refusal mapping. It is now inlined in `spline_face.rs` beside `StoreRefusal::said()` and four topo matches. Restore one home.
   - `MeetingBox` is built at the call site from `root.0[0]` and `isolated.speed`. Make it a method on `Isolated`, so that all four mints are their searches' own results.
   - The corner row's `Interval` half hands `corner_of_root` an `At` it built itself. Make it exercise the door, or say what it pins.
10. **Checks.** Run the topo and sweep fast sets in full, editor-core and step-import, clippy, `scripts/run-gates.sh`, the ε 1e-6 and 1e-12 rows of the corner and composite modules, and the slow rows of every file you touch. The reviewer ran none of the full sets.

Push after each item that stands on its own. When items 2 to 10 are done, report to the orchestrator session `session_013mPGJ2tTi93avT9LQ3X7aF` with `send_message`: the head, each item done or not and why, what moved, and what ran. Item 1's diagnosis goes to me first, on its own.

## The review, verbatim

# Review: PR 9200 (the door takes the enclosure; a corner's root is a crossing) at `d46e362660`

**Verdict: NOT-MERGEABLE-AS-IS.** The door half (item 1) holds up under mutants. The corner half (item 2) moved answers: a real body that built at the base `4c9c76dfdd` refuses at the head, and an edge lying in the moved plane is now rooted at its end instead of refused.

Rows: branch `scalar/review-door-takes-the-enclosure` at `25279e426b` (three rows, all red at the head, no trailers).

## Findings

**1. MAJOR, DEMONSTRATED. A transverse root a few ε inside the carrier's end is no longer a root; an end-to-end offset that built at the base refuses.**
- `offset_derive.rs` `plane_spline_root`: a window that touches a domain end is read as "the end's own reading" and answered `Short`. The crossing table leaves such a window whenever the root is within about 11ε of an end (its end reading is in the band's gap).
- Unit, segment `(-1,0,0)→(0,0,0)`, plane `x = −kε`, seed 1.0, ε 1e-9 (base → head):
  - k = 0.5: `At(0.9999999995)` → `At(1.0)` (an `End(Stop)` meeting at a zero-length bracket);
  - k = 1.5: `At(0.9999999985)` → `Short`, corner takes `t = 1.0`;
  - k = 2.5, 3, 5, 8, 10: `At(root)` → `Short`, corner `Escalated(offset_vertex_agreement)`;
  - k ≥ 12: `At` both sides.
- End to end, `sweep` `encl_curved_loft_shell`'s `twisted_loft(0.3)`, `replace_face_offset(top_cap, d)`:
  - d = −0.5ε, −1.5ε: base OK → head `DescriptionUncertified` (`StatedImage` / `EndpointStart` escalated);
  - d = −3ε, −5ε, −8ε: base OK → head `Escalated(offset_vertex_agreement)`;
  - d ≤ −10.5ε, and every outward d, and the prism at every d: same at both.
- This falsifies the body's "No answer moved" and "only windows at an end gives `Short` as before". At the CI's ε = 1e-6 row the same window is 2 µm to 11 µm, an ordinary offset size.
- Rows: `review_a_root_a_few_eps_inside_the_carriers_end_is_a_root` (topo), `review_a_twisted_lofts_cap_moves_inward_by_a_few_eps` (sweep).

**2. MAJOR, DEMONSTRATED (unit level; no end-to-end body built). An edge lying in the moved plane is rooted at its end.**
- For a spline carrier the pose is always `Isolated` (`curve_face/pose.rs:340`, "no pose is decided ahead of the composite's pieces"). So `plane_spline_root`'s `Pose::Lies → Unsupported` and `Pose::Tangent → Graze { sine: 0.0 }` arms never run.
- A carrier in the plane comes back as a refusal with one window `(0.0, 1.0)`, `Unsettled(Tangency)`. The test `w.window.0 > domain.0 && w.window.1 < domain.1` does not tell a whole-carrier window from an end window, so the answer is `Short { near_gap: 0.0, near: true }` and `corner_of_root` returns `Ok(Ok(1.0))`.
- Base: `Err(Unsupported("the edge lies in the moved plane"))`. The same holds for a carrier within the band everywhere (base `Unsupported`, head `Ok(1.0)`).
- The function's doc and the PR body both say this case is `Unsupported`, as before. No row at the head covers it.
- Row: `review_an_edge_lying_in_the_moved_plane_is_refused_not_rooted_at_its_end`.

**3. MINOR, DEMONSTRATED. The composite mint's `length()` is unpinned.** Halving `Encloses::length` for `composite::Bracket` (`walk.rs`) leaves every row green: geom-brep's fast set, the composite / `door_reach` / `store_rows` slow rows, and topo's reach, corner and face-reading rows. The same halving goes red for `Bisected` (3 geom-brep rows, 1 topo), `Advance` (2, 1) and `MeetingBox` (1). The corner row asserts `reach.along() < 1e-6·zero`, which gets easier as the reach shrinks. The composite is the door the corner now stores through.

**4. MINOR, BY-INSPECTION; a P1 row is owed before 9147's shallow-bracket build merges. `corner_apart` and `gap_within_eps` without the reach.**
- Sound today: every reach I measured through the corner was 0 or one float step (1.1e-16 m), including slopes 1e-3 to 1e-7 against the plane.
- Not sound once a shallow crossing is held in a bracket about `2Kε/s` long: that is at least 20ε, against a pairwise threshold of ε to 2ε. Two candidates the door admits can stand on either side of `corner_apart`'s verdict against a second candidate.
- The row's "Residue" names only "a lane at an enclosure scalar", not the `f64` shallow bracket. I could not build the case on today's adjacent-float bracket.

**5. MINOR, DEMONSTRATED. The roster can be evaded and stay green.** With `use geom_core::solved::Encloses as Holds; impl Holds for AnyPair` (a public pair type) and a macro `impl $tr for $t` appended to `geom-brep/src/roots.rs`, `enclosure_mints` passed. (The roster reads text; I did not compile the two impls.) It also reads only `crates/*/src`, so `benches/`, `demos/`, `tools/` and any crate's `tests/` are unread.

**6. MINOR, BY-INSPECTION. The sweep missed the sibling 60 lines above.** `offset_derive.rs` near 1571–1607 (the level-row section) still runs `boundary_section` plus the `f64` `bisect` and stores the root (`LevelRow { at: v }`, then `wall_row(wall, fixed, v)`) with no door. It is the solver this PR removed from `plane_spline_root`, and it is on neither the sweep table nor the unit row's site list.

**7. MINOR, BY-INSPECTION. Kernel-fault kinds are set aside as "decided".** `CornerVerdict::Unread { why }` can hold a `CrossWhy` whose `fault()` is `Some` (its doc: "a reader fails loud on it rather than set it aside"), and `Unstored { why }` can hold `Desync` or the `UNHELD` kinds that the three topo readers treat as invariant faults. `step-import/src/build.rs:2549` counts both as `decided = true` ("no root here"), and `corner_of_root` passes them over on a derived section.

**8. NOTE, DEMONSTRATED. Which of two meetings is taken is an `f64` comparison on the seed.** Roots at 0.25 and 0.75: seed 0.5 takes 0.25, seed 0.5 + 2 ulp takes 0.75. Same rule as the base; it is a choice made before the door, not a decision row.

**9. NOTE, BY-INSPECTION. An end's zero-length bracket does not enclose the root.** `Bracket::end(t)` is `over = (t, t)`, length 0, while the walk proved only that the root is within the band's zero of the end by arc (`near_end`, `past_the_end`). `Encloses`'s doc says the enclosure holds the model's root. This is 9147's type; the trait doc here states the stronger thing.

**10. NOTE, BY-INSPECTION. Lengths at `f64` are rounded to nearest, not up**, for `Bracket`, `Bisected` and `Advance` (`.hi()` is the identity at `f64`); `MeetingBox` alone rounds outward. `Advance` also rests on a unit direction (a `UnitVec3`, unit to rounding). The shortfall is a relative 1e-16.

**11. NOTE, BY-INSPECTION. A candidate outside a bracket whose sign re-read straddles** now comes back `Unbracketed(Some)`, an escalation, where it was `OutsideBracket`, a kernel fault.

## Claims

1. **Held.** `decide_admit` refuses outside with `Outside`, refuses NaN, unordered or negative with `Unbounded`, hands on `length()`; `Checked` has no `reach`. Mutants A and B both go red on the door's own rows.
2. **Held as upper bounds, with notes 9 and 10.** `Bracket` and `Bisected` use a hull bound on the speed over the whole piece and the outer width. `MeetingBox`'s speed is `speed_sup` over the carrier's whole domain, not a sample. Not measured against an exact arc length.
3. **Partly falsified.**
   - The roster is evadable (finding 5).
   - Constructors: all four are private or `pub(crate)`, with `stated` under `cfg(test)`. `MeetingBox` is built only in `settle` from `Isolated`, whose only non-test constructor is `isolate`.
   - `Isolated` is existence and uniqueness (Krawczyk image strictly inside, determinant excludes zero).
   - A span end's bracket: nothing proves the root is at the end (note 9).
   - `test_support::enclosure` is behind `cfg(any(test, feature = "test-support"))`, a feature gate, not test-only. `gate-features` and pncad-py's `test-support` feature enable it in non-test builds, as they do `fixture`.
4. **Held, nominally.** `changes_sign` runs before the door on `ends()`. It reads `lo.lo()` and `hi.hi()`, which are the same two numbers as `over()` today. Three door entries have no re-read at all: `Advance`, a composite span end, and `MeetingBox`.
5. **Held.** All four readers map `Outside` and `Unbracketed(None)` to `UNHELD`; none told them apart. `OutsideBracket` and `roots::unadmitted` have no leftover reference. See note 11.
6. **Falsified** (findings 1 and 2). The `Interval` half of the corner row runs `cross` and `Place::stored` directly, not `plane_spline_root`, as disclosed. I found no path where an `f64` root reaches `T` past the door in `corner_of_root`.
7. **Sound today, not after 9147's build** (finding 4).
8. **Held for A and B; one uncaught mutant** (finding 3).
   - A is red at the door (3 rows), composite (2), conic (5), line (2), spline-face (2), corner (1), and 6 topo reach / face-reading rows.
   - B is red at the door, composite, conic (3), line and spline-face; not at the corner, as disclosed.
9. **Corrected.** `Ssi` was not dead: `plane_spline_root` produced it (`.map_err(CornerVerdict::Ssi)`) until this PR removed the producer. A tangent touch now reads `Unread(Touch)`, not `Graze`. User-facing text changed: "the corner's section refused: …" is gone, and the new arms print `{why:?}`.
10. **Held.** Both markers are in the homes the designers' record gives. `recourse_roster` is red at the head on `sym/scalar.rs: sign_within`, a file this diff does not touch, and is filed under `work/green/`. The "Measured" section's "No answer moved" and "as before" are not accurate (findings 1 and 2).
11. **One hit** (finding 6).

**Merge commit `d46e362660`:** the only conflict was the row file; both sections are kept (a blank line is missing before "## Measured"). No crate file differs from `d5362883ec` except what main brought.

**Dependence on today's adjacent-float bracket:** finding 4. The corner row's `reach < 1e-6·zero` and `|t − 0.7| ≤ 1e-15` are on a transverse crossing and should survive. The end-window range in finding 1 is set by the composite's end reading, which 9147's build changes; re-measure it then.

## Style

Questions exercised: Q1, Q2 (prose grep over the touched files), Q3, Q4, Q5, Q6, Q7. Q8 not done: I did not read `replace_face.rs` or `offset_derive.rs` end to end.

- **Q1, sure.** One fact in three shapes. `Held::along()` (`cross.rs:188`) derives arc and parameters per mint in `T`; the three `Encloses` impls derive them again in `f64` with the same two-line `over()` body copied in `walk.rs`, `half_angle.rs` and `line_patch.rs`; `Along::metres()` (`cross.rs:256`) is a third spelling and has no production caller left at the head.
- **Q1, likely.** `roots::unadmitted` was "the one spelling of that mapping". It is now inlined in `spline_face.rs:1231`, beside `StoreRefusal::said()` and four topo matches that each spell the same four kinds.
- **Q5, sure.** `plane_spline_root`'s doc ("A carrier lying in the plane, or touching it, is refused") describes two arms that cannot run for this door.
- **Q5, likely.** `Graze { sine: 0.0 }` states a measured sine nothing measured.
- **Q3, sure.** The corner row's reach assertion is monotone the wrong way (finding 3). Its `Interval` half ends by handing `corner_of_root` an `At` it built itself, which can only pass through.
- **Q2, likely.** `Encloses`'s rule ("no constructor outside that search") is held by doc and a name roster that says itself it cannot see constructors.
- **Q7, likely.** `MeetingBox` is a private two-field struct literal built at the call site from `root.0[0]` and `isolated.speed`; the other three mints are the searches' own result types. A method on `Isolated` would be the same shape as the others.
- **Q7, unsure.** `{why:?}` Debug dumps in `CornerVerdict`'s `Display` (a `CrossWhy` with a whole `Indeterminate`) read badly beside `why.said()` one arm down.
- **Q6, sure.** The `corner_apart` deviation is recorded on the row but not scheduled against 9147's build. The concrete-at-`f64` deviation is an improvement over a bound the allowlist refuses.
- **Q4, likely.** Fix-mints-the-defect: the lane closing "containment spelled by hand" added a hand-kept roster of names.

## Executed

- Cold build of the head (geom-core, geom-brep, topo, sweep) and of the base `4c9c76dfdd` (topo lib, sweep tests; own target dir after a shared-dir collision).
- Probe of `plane_spline_root` + `corner_of_root` on about 40 fixtures at both commits (tangent, near-tangent, two roots, roots 0.5ε to 5000ε inside each end, in-plane, shallow slopes), with `cross`'s raw answer at the head.
- End-to-end: prism and twisted loft, cap offset ±{0.5 … 1e6}ε, both commits.
- Mutants at the head: A, B (door); every mint's length halved. Rows run under each: geom-core `solved`, geom-brep lib fast set (1 859), topo filtered (about 440), plus the composite / door_reach / store slow rows under the length mutant.
- `enclosure_mints` (green; green again under the evasion), `recourse_roster` (red, main's).

**Not executed:** the unmodified full topo and sweep fast sets, editor-core, step-import, pncad-py, clippy, `run-gates.sh`, the ε = 1e-6 / 1e-12 rows. Nothing measured against an exact arc length.

## Deviations

- `plane_spline_root` concrete at `f64`: disclosed; better than the brief given the bounds allowlist.
- `corner_apart` without the reach: disclosed; owes a scheduled row tied to 9147's build (finding 4).
- `OutsideBracket` and `Ssi` retired: disclosed. `Ssi` is described as dead when this PR killed it.
- Silent: the `Short` rule now covers whole-carrier windows and real roots near an end (findings 1 and 2); the level-row sibling is left out of the sweep (finding 6).
