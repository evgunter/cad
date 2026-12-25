# Second review of PR 10816, frozen head `a3f356fcb`

**Verdict: NOT-MERGEABLE-AS-IS.** There is one MAJOR: the split loses unions that main builds, and they fail as `ResultInvalid`. The face reading itself held up. I found no wrong volume, no panic, and no unexplained silent answer.

Rows, probes and mutants are on `splice/review2-10816-ridge-rows` (`4a9034dad`, on the frozen head). "Mutant n" is `RV_MUT=n`, listed in `analysis/splice/joined-run-battery/review2/README.md`. "Main" is `origin/main` `9fbeef97b` where I say so, and otherwise the merge base `729711c14`.

## Findings

**1. MAJOR. The split loses right results that main builds, and the PR says only one is lost.** Sure. DEMONSTRATED. `crates/topo/src/boolean/reduce.rs:1618` (both pieces requeued at `j`).
- **Minimal pose:** a triangular bar stands on a brick. Its ridge starts 50ε inside the side, 0.5ε over or under the top, and leaves over the side at a sine of 1e-2.
- **Result:** `bar ∪ brick` refuses as `ResultInvalid { NotFinished [StaleContactDeclaration { EdgeFace }] }` at ε 1e-6, 1e-9 and 1.37e-12. `origin/main` builds it at all three, with the right volume.
- **Row:** `planar_lane_rows::a_ridge_resting_on_a_face_beside_its_side_unites_with_the_brick`, red on the head.
- **In a family of 5,000 operations** (`rv2_bars`, seed 3, ε 1e-9), 15 that `origin/main` gets right are lost:
  - 12 are unions refused as `ResultInvalid`.
  - 3 are one pose (469: `A∪B`, `A∖B`, `A∩B`), refused as `Containment(Loop(Boundary))` with margin 9.56ε. That line crosses two sides 44ε apart, each crossing over 50ε from the corner.
  - 48 are gained and none is wrong. Both kinds of loss appear at the other two ε as well.
- **Cause:** the split plus the re-reading of the same face. With no joined run read (mutant 1), or with the pieces going on from the next face (mutant 5), none of the 15 is lost. In this family the head gets 835 right, mutant 1 gets 851 and mutant 5 gets 854.
- **Likely mechanism, by inspection only:** the short piece reads `(Zero, Zero)`, is recorded in `contacts.in_face` (`reduce.rs:1682`), and the result's census finds no contact to witness it.
- Going on from the next face is not a fix as it stands: it turns `both_pieces_of_a_line_split_beside_its_end_are_read_against_the_face_again` red.

**2. MINOR. "No body is known that needs the split itself" is false.** Sure. DEMONSTRATED. (PR body; the battery README; "What the split itself brings" in the row.)
- A bar over a wedge's side builds three operations at the volumes that clipping gives. With no joined run read they refuse as `Coincidence(VertexOnFace)`. The merge base refuses them too.
- Row: `a_ridge_passing_over_a_side_beside_its_crossing_builds_by_the_split`, green on the head at ε 1e-9 and 1.37e-12. At 1e-6 it allows a typed refusal. It would be the first body-level row that holds the split.

**3. MINOR. `unread_to` refuses over the very member whose place was just found.** Sure. DEMONSTRATED. `face_reading.rs:550`, `:871`.
- When the boundary pass can't read a member and `search` finds the place on it, `unread_to` reads the same member again up to that place, finds it still open, and refuses. I traced one pose (`rv2_plane`, cubic, 87).
- Of 1,067 poses of a straight edge stated as a cubic, with every feature over 12ε apart, 74 refuse. Without `unread_to`, 7 do.
- It is loud, and main also refused all but 2 of the 74, so little is lost. `unread_to` can't simply go: without it, 114 other poses skip a nearer place.

**4. MINOR. Two parts of the end's-run reading are held by no row.** Sure for the four row sets I ran. DEMONSTRATED.
- Removing the search on a run (mutant 8, `face_reading.rs:533`) leaves all 64 rows I ran green, though it is live: it turns 24 clear cubic poses from an answer into a refusal.
- Removing the refusal of an unread stretch (mutant 9, `:555`) also leaves them green, and changed nothing in 2,500 cubic poses.

**5. MINOR. The reason given for the one lost seam operation is not the whole one.** Likely. DEMONSTRATED.
- The PR says it rests on counting a place within the band of the root as on the run. With a strict order instead (mutant 4: a place past the root is off the run however near), it still refuses, with the same margin. So the seam's place is not read past the root at all.
- It builds only if joined runs are not read (mutant 1).

**6. NOTE. An unread stretch is dropped once some place is found.** Unsure that it can be reached. BY-INSPECTION. `face_reading.rs:548-558`: `found.stretch` is looked at only when there is no nearest place. A nearer place whose stretch is unread would be passed by in silence, against the doc at `:496`.

**7. NOTE. The straddle arm can now receive a boundary split, and its comment does not hold for it.** Likely. BY-INSPECTION. `reduce.rs:1593`. The sides are record-aware, so an end within the zero band can read `Positive` beside a curved face. A joined-run split then takes the first arm and goes on at `j + 1`, so further sides of this face are not read. Main failed loud there. I built no pose.

**8. NOTE. One in-band place refuses the whole reading.** Likely. BY-INSPECTION. `face_reading.rs:842`: the `?` returns on any place on the stretch, including one farther than the nearest, which the pieces would read again anyway.

## The ten claims
1. **Held where I ran it.** Every silent or skipped pose I looked at has its start within the band of a side, so the end owns it. Covered: lines and arcs 4,000 poses each and cubics 2,500 on a plane, 900 on a cylinder, fewer at the other ε. `f64`, `Dual64` and point-box `Interval` agreed on all 262 poses compared. Not checked: wide boxes, and fuzz on a sphere or a cone.
2. **Held, with two exceptions.** Against the merge base, 2 of 4,000 line poses with the side past the root newly refuse. One has a corner 5.2ε off the line, the other a start 9.7ε from a side. No newly silent or wrong answer.
3. **The reading is what C5 asks** ("Where on that stretch the root stands changes nothing"). The stated reason is only partly true (finding 5).
4. **Held as far as run.** Cubics that start slowly refuse typed, those I read from `cross`; none was silent.
5. **Held.** The split loop found every place on every clear pose it did not refuse: 659 of 662 lines, 594 of 700 cubics. Thin wedges skipped nothing.
6. **Termination held**: no endless loop in 3,000 poses. **"The answers are right" is broken at body level** by finding 1.
7. **Broken** if it covers a member read in the gap: pose 469 is right on main and refuses now.
8. **Held for cases**: I found no case left unread. Two texts are stale (style 1 and 2).
9. **Mostly held.** Mutants 1, 2, 3, 4, 5, 6, 10 and 11 each turn a row red; 8 and 9 do not.
10. **The battery numbers reproduce exactly** against the merge base: 22 and 23 gained, 1 lost, none wrong. As a statement about the unit, "1 lost" and "no known body needs the split" are both false (findings 1 and 2). I did not check that every listed red is main's.

## Fixes a to g
- **a. Confirmed.** Past-root poses agree at three scalars, and mutant 6 turns the scalar row red.
- **b. Confirmed on the two batteries, but over-stated** (finding 2).
- **c. Confirmed.** In my own prism family the same 16 operations hit the germ fault with and without the joined run read, against 4 on the merge base. The row pins it.
- **d. Confirmed.** Mutant 5 turns only that row red. What it pins is also what finding 1 rests on.
- **e. Confirmed**: the gate is gone and slow starts are not silent.
- **f. Confirmed.** Mutant 3 turns the corner row red. It overshoots (finding 3).
- **g. Confirmed.** The three rows are closed with reasons, both *Not yet* entries are gone from C5, and `work.py lint` is clean.

## Deviations
- **Disclosed and scheduled:** a boundary meeting past the root, against the row's *Done when*; Ev ruled on it in PR 10825.
- **Silent:** the operations lost in finding 1.

**The next unit:** nothing here blocks it, but finding 1 is its problem arriving early. PR 10825 says 42 operations are lost because later steps don't expect an edge recorded as lying in the wall. Here a short piece lying in a plane face already does that. A fix that only suppresses the record would have to be undone there. `past_the_run`, `to_the_root`, `RUN_HALVINGS` and the second reading exist only to stop at the root, and should come out with it.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for the face reading and the sweep's arms. **1 and 3 matter most.**
1. **`OnSpan::Joined.several` has no reader left** (`cross.rs:78`; set in `face_reading.rs:211`). Only rows look at it, and its long doc still explains it to readers. Sure.
2. **`OnSpan::Joined`'s doc gives one orientation only** (`cross.rs:61-64`): the boundary "leaves the end off the face and a root in it". The unit's point is that both count. Sure.
3. **`on_the_run` and `on_the_trim` are near-parallel**: gather, find the unread, search, choose, store. They already differ on what a dropped stretch means (finding 6). Likely.
4. **`TwoPlaces` now has two meanings** (`mod.rs:4205`, `face_reading.rs:546`). Its words say that a crossing is one meeting with at most one place. On a run it means that no place could be shown nearest. Sure.
5. **`on_the_run` is hard to follow**: `run` is shadowed by a different thing, places from two overlapping reads are merged with duplicates, and `unread`, `unread_to` and `past` interact. Likely.
6. **`RUN_HALVINGS`, "a kilometre to a nanometre"**, does not reach the band at ε 1.37e-12. The doc says nothing rests on it. Unsure that it matters.

## Ratings
- **Idiom and structure: 3.** Reading from the end is a real simplification and deletes a lot. The two re-readings are delicate, and one over-refuses.
- **Test quality: 3.** Eight of ten mutants are caught and the reader rows are sharp. No body-level row held the split, and no battery had a bar resting on a face.
- **Honesty of docs and comments: 4.** The counts reproduce exactly and limits are stated plainly. Two general claims go past what was measured.

## What I ran
- **Ran:** ten mutants against the end-rule and face-reading rows and part of the planar-lane rows, at ε 1e-9; reader fuzz at three ε; the split loop; three body families against the merge base, and the 5,000 against `origin/main`; both batteries on both trees, and the seam battery under mutants 1 and 4. Volumes came from half-space or polygon clipping.
- **Did not run:** the author's full suites, the slow set, `clippy`, batteries at other ε, the first review's probes, `Interval` over wide boxes.
- **Not examined one by one:** 151 loop poses with a feature near the band, where the places found differ from plain geometry. The 12 I read are sides within the root's gap, a corner within the band, or a start on a side.
- **Memory** ran out twice during builds. The build it killed was rerun.

Started 01:34 UTC, ended 02:36 UTC, 2026-12-25.
