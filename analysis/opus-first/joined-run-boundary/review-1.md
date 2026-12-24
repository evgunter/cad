# Review of PR 10816 at `ec8845c2e` (merge base `3f1bfd0b3`)

## Verdict: APPROVE-WITH-FIXES
Fix or answer findings 1 and 2 before merge. I found no wrong volume and nothing newly silent. At `f64` the split is right wherever I tried it. But the head refuses at `Interval` where main answers, and none of the PR's evidence from whole bodies depends on the new split.

"Main" below is a build of the merge base. Line numbers are at `ec8845c2e`. ε is 1e-9 unless stated.

Pushed to `splice/review-10816-rows` (`4f76d1c96`):
- **One test row**, red on this head (finding 1).
- **My mutants and probes as a patch**, in `analysis/splice/joined-run-battery/review/`. Mutants are switched on with `ZZ_MUT=<n>`.

## Findings

**1. MAJOR, sure, DEMONSTRATED. Past the root, the answer at `Interval` is not main's.** `face_reading.rs:677`, `:718-721`.
- **Case:** a cubic over a brick's edge starts 100ε from the edge and crosses the plane 50ε before it, in either orientation. The head refuses `BesideTrim(Member)`. Main reads `NoInterior`, as `f64` and `Dual64` do on both builds. It is the same at ε 1e-6, 1e-9 and 1.37e-12.
- **Contradicts:** the body's "main sees nothing, and so does this PR".
- **Mechanism (likely, by inspection):** a member that the pass leaves unread is asked at the point of its window nearest the end. A window that starts before the root is therefore never "past the run", even if the meeting is.
- **Limits:** it depends on the control points' rounding: the same line with its net built another way answered. My row calls `wall_crossing` directly; I did not run a Boolean at `Interval`.
- **Row:** `a_joined_run_over_the_faces_edge_reads_alike_at_every_scalar`. I found no joined-run row at `Interval` in the PR's `end_rule_rows`.

**2. MAJOR (evidence and test claims), sure, DEMONSTRATED. No body-level evidence depends on the split.** Mutant 4 makes `leaves_at_the_end` always true, so no joined run is read against the boundary at all: silent in both orientations. With it:
- The rim battery still gives all 22 newly right operations, the seam battery all 23, and neither loses any of main's right ones. The lost operation comes back.
- These stay green: `a_rim_between_the_crossing_and_the_edges_end_is_met`, the needle row `an_unglued_pair_parallel_at_the_arm…`, and the three prism rows in `planar_lane_rows.rs`.
- Nine unit rows go red, so the split is held there and only there.

So the 22 and 23 come from deleting the joined walk's refusal, not from reading the boundary's meeting. Two texts are false:
- The rim row's "Red (`B ∖ A`) where the rim on the way is not read as the edge's meeting" (test file, `:249`).
- The needle row's "where it is split" (`a_corner_reads_only_its_own_sectors.rs:155`) is held by nothing there.

This doesn't argue against the ruling. The PR should say what its batteries show, and add a body that needs the split or say that none is known. I found none in about 3,000 operations.

**3. MINOR, sure, DEMONSTRATED. Valid operands newly reach a kernel fault.** The case is a triangular prism whose edge starts 0.5ε off a brick's face plane, with the brick's side on the run (`zz_body_plane`, 240 operations).
- 15 operations go from `CurvedPierceUnsupported` to `ClassificationInvariant { "germ record without a clean In/Out transition after rewrite" }`, at each of the three ε.
- The fault is latent on main, which gives it on 5 other operations of the battery. It also appears under mutant 4, so the split does not cause it.
- The body doesn't mention it, and I found no row for this shape. It needs one.
- In the same battery 15 operations are newly right, none lost, none wrong.

**4. MINOR, sure, DEMONSTRATED. `past_the_run`'s tolerance about the root gains nothing measured and causes the one loss.** `face_reading.rs:531`, body "A place within the band of the root is on the run". Mutant 13 leaves out only places not decided apart from the root:
- All 22 and 23 stay right, the rim row with the six cone poses stays green, and the lost `B ∖ A` builds right.
- One unit row goes red (`a_joined_run_over_the_faces_edge_meets_it_in_either_orientation`).

The rim does stand at the root in the six poses, but they don't rest on this reading. The reading also takes a distance in the band's gap (ε to Kε) as "on the run" without escalating. I still think it is a fair reading of C5 ("the two are one meeting, and it stands at that point"), and PR 10825 would split there anyway. Correct the stated reason, or drop the tolerance until the next unit.

**5. MINOR, sure, DEMONSTRATED. "Both pieces read that face again" is held by no row.** `reduce.rs:1606`. Mutant 10 requeues from the next face instead. It survives the 61 rows I used, the corner rows at 1e-9 and 1.37e-12, and 328 lines of body probes. Removing the arm (mutant 9) does turn the corner row red.

**6. NOTE, likely, BY-INSPECTION. `leaves_at_the_end` assumes near-constant speed at the end.** `face_reading.rs:557-575`. The step is Kε over the end's own speed. On a spline that starts slowly, the step can land far down the span and skip a real run silently. I couldn't reach it: `cross` refuses such splines first (`EndRunRead::Budget`), and in 240 single-piece and 240 two-piece poses taking the gate out changed nothing. What protects it is another module's budget. No row goes red without the gate (mutant 3), so it is only an optimisation today.

**7. NOTE, sure, DEMONSTRATED. A touch whose arc crosses the boundary is silent on a plane.** `reduce.rs:6813` (`TouchOnFace(None) if planar`). It gave 528 circle poses `NoInterior`, all with the curve within ε of the plane until past its root. The 27 such poses in my fuzz answer the same on main. It is main's own and belongs to the next unit.

**8. NOTE, unsure, DEMONSTRATED at the reader only. A nearer member read in the gap is dropped when a farther place is found.** `:754-771`. A line passing a brick's corner at 2ε to 8ε and then its side is split at the side, and the corner's gap is not mentioned. Main escalated on those with its own margin. The doc says the other member is the pieces' to read, but the piece from the end to the split holds no root, so this face's reading doesn't ask again. I didn't trace whether another face's reading does.

**9. NOTE, sure, BY-INSPECTION. Three tracker rows are still `open`** although their new paragraphs say that nothing is left: `a-joined-run-to-several-roots…`, `a-joined-shallow-bracket…`, `a-joined-meetings-searched-root…`.

## The ten claims
1. **Held where run.** Fuzz against main, about 11,300 poses (line and circle on a plane, line on a sphere): every pose main answered silently or refused with the edge between end and root is now split at the edge, except the touches of finding 7 and 76 sphere poses that refuse as on main. Line, circle and cubic agree at `f64`, `Dual64` and `Interval`. At 1e-6, two of the six circle poses escalate. Not probed: torus; cone and cylinder only through the batteries.
2. **Broken at `Interval`** (finding 1). Held at `f64`: every past-the-root pose in the fuzz answers as main does.
3. **Broken in part** (finding 4). The lost operation rests on it; the six cone poses do not. As a reading of C5 it is defensible.
4. **Not broken** (finding 6). A curve that comes back within the band can't be `Stays`, since `between` certifies the whole way.
5. **Held for the choice** of the nearest: mutants 5 (refuse) and 6 (farthest) each turn one row red. C5 supports it, since each piece's end owns only its own run. Re-reading finds the others by inspection, but see finding 8. My two-edge bodies all refused downstream.
6. **Held.** It ends, because each split is strictly inside and apart from the end. The plane battery has no wrong volume. The re-reading is untested (finding 5).
7. **Held in the batteries.** 92 operations moved to a `BoundaryMeeting` refusal, all refused on main. Finding 1 is an exception at the reader.
8. **Held for code.** No live code or design page cites the deleted names; tracker history does. C5's *several roots* entry could go: I saw no `several: true` in the probes that print it.
9. **Partly.** Red as they should: mutants 1, 2, 4, 5, 6, 8, 9, 11, 12, 13. Green: 3, 7 (an undecided stretch refuses although a place was found) and 10. The rim row does not go red for what it names (finding 2).
10. **Counts held:** 22, 23, 1 lost, 0 wrong. Of the reds I checked only the corner row at 1e-6, which has the same margin on main.

## Deviations
- **Past the root left out:** disclosed, and ruled since.
- **Silent:** finding 1's refusals, finding 3's faults, and that the body results don't come from the split.
- **For the next unit:** this branch lacks PR 10825's text. `past_the_run` and `Whose::End`'s run are the one place to widen, so nothing here blocks it. Finding 1's refusals will need the member read, not only the run widened. Findings 7 and 8 are on its ground.

## Style
Exercised: Q1 to Q7. Q8 only for `face_reading.rs` and the arms touched in `reduce.rs`.
- **(matters most) Test docs that name a red they don't have** (Q3, Q4; sure): finding 2. Probably a class: sweep the PR's other "Red where…" lines with mutant 4.
- **`on_the_trim` now does two jobs** (Q1, Q7; likely), `face_reading.rs:656`. `Whose` is matched in three places, and the two modes differ in what several places, an undecided stretch and an unread member mean. The doc spends more words on the exceptions than on the rule.
- **`Stored` no longer means stored** (Q5; likely), `store.rs`. `Stored::at_end` is a span's end that no door stored, and the `on: Root` field exists to tell the two apart.
- **`OnSpan::Joined::several` has no production reader in `topo`** (Q7; likely), `cross.rs:78`.
- **`RunRead::at`, `At` and `holds` survive only under `#[cfg(test)]`** (Q7; sure), `stretch_reading.rs:164-186`, `:538`. The rows test a reader that the code no longer has.
- **`FaceReadingRead`'s doc is stale** (Q5; sure), `face_reading.rs:74`: "Whether a touch is clear of a face's boundary" now also holds `EndLeft`.
- **The battery is not built or run by anything** (Q6; likely). Its README says so, but the body's numbers rest on it.

## Ratings
- **Idiom and structure: 4.** One path replaces two, with a net deletion; `Whose` strains the shared function.
- **Test quality: 3.** The unit rows are sharp in both orientations. The body rows don't test the feature, and re-reading and `Interval` are unheld.
- **Honesty of docs and comments: 3.** Gaps and the loss are disclosed and the counts are exact. The attribution is wrong, and one past-the-root claim is false.

## What I ran
- **Both batteries** on main, the head and mutants 4 and 13 in full; under 2 and 12 the seam battery in full, the rim battery in full under 12 and without the box under 2.
- **The 61 rows** of `end_rule_rows`, `face_reading_rows` and `planar_lane_rows` on the head, all green, and under all 13 mutants.
- **The rim and corner rows** at the three ε on the head and under 9 and 10; at 1e-9 under 4 and 13.
- **`topo`'s `boolean::` tests**, about 870 of 1,270 before a 10-minute cap: one red, `every_withdrawn_tolerance_stays_withdrawn`, which the body lists. I didn't check it on main. Under mutant 10 `the_consumers_paths_never_contradict_the_exact_oracle` failed once in that loaded run and passed alone; unexplained.
- **`work.py lint`** on my branch: ok.

**Not run:** the full suites, the slow set, clippy, `geom-brep`'s own tests, a merge with today's `origin/main`, and torus or spline-face bodies.

Started 22:53, ended 23:52 UTC, 2026-12-24.
