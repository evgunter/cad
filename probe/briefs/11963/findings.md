# PR 11963, single FULL review: decisions, then the report

Decided 2026-12-28 by the orchestrator. The review counts: 0 MAJOR, 3 MINOR, 1 NOTE. No second review; I read the fix pass.

- **MINOR 1: TAKEN, with the author's cure**, checked by hand: the rise over the middle at a parameter `u` past it is `2·sin(u/2)·(rate·cos(u/2) − here·sin(u/2))`, so for a half run `h` of at most half a turn, and `rate` the greater of the two ways, none is over `2·sin(h/2)·(rate + max(−here, 0)·sin(h/2))`. The conditions:
  1. `h` is held at half a turn before the bound is taken, and `rate` and `max(−here, 0)` are read as bounds that hold for every member.
  2. Where the wave is nothing BY FORM (a plane level by construction), the greatest is still nothing by form: a `min` can lose that. One row at `Sym<Interval>`.
  3. The lowest point is held the same way as the highest.
  4. The two red rows of the review go green, and join the suite.
  5. Boxes are counted against the WALK, and no longer only against the plain difference: the review's 5,000 on each of its two seeds and 5,000 on one more, at both box scalars, moving height, tilt, size, centre, root and end. The aim is none lost. What is still lost comes to me as a table before it is described anywhere.
  6. The bits that move at `f64` are counted; an answer that moves is named.
- **MINOR 2: TAKEN.** With 5 at none lost, the line says "either walk" again. If it is not none, the row names the loss.
- **MINOR 3: TAKEN**, all three: a run of more than one turn, the second semi-diameter with its sign through `between`, the middle's diagnosis ahead of the crests'.
- **NOTE 4: TAKEN, by enforcement.** No caller outside the file: the door is made private, or takes something that only an affine distance can give. A sentence alone will not do.
- **Q1: TAKEN IN PART.** The tracker row of the harmonic's ranges gets this reading, `ArcWindow`, `offset_extent`, and the reason for the half-angle test (a cosine test misplaces the crest by a rounding of the radius). No code moves in this PR. The doc of `at_the_crests` names the other two in one line.
- **Q4: TAKEN**, all the stale docs. **Q2: TAKEN**: the derivation in one place. What keeps the open bound beside its answer is `recorded_run` above it: say who holds that, at the place that relies on it.
- **Q3: TAKEN.** `answered > 0` goes. A written table of poses that must answer over a box (short runs at a tilting plane among them) replaces it, and the drawn rows only look for a wrong answer. The same for `decided > 0`.
- **Q5: TAKEN**, a sentence. **Q2 on `Unbounded` as a tag: ARGUED DOWN** where NOTE 4 is enforced; otherwise it is the same fault.

---

# Review of PR 11963 at the frozen head 5f61ef7667

## Verdict: APPROVE-WITH-FIXES

No definite answer was wrong, at `f64` or over a box, and no record differed from its members'. The closed form is accurate. There is one real loss: over a box in which the plane tilts through the level pose, the walk certified runs that the crests now leave undecided. The PR's text says otherwise. I grade it MINOR because it fails safe (a refusal, not a false certificate) and I found no document that turns on it. If losing certificates counts as MAJOR here, this is the finding to regrade.

## Findings

**MINOR 1. A box that tilts the plane through the level pose loses answers that the walk gives.** DEMONSTRATED, sure.
- **Cause:** `at_the_crests` takes the hull of crest and end where the crest's place is open. About the level pose, the wave, its rate and `past` all straddle zero. The hull then holds the crest of the whole conic, however short the run is.
- **Tidy case:** a unit circle, a run from its anchor, and a plane hinged at that point by ±`turn` rad, in a band of 1e-9/1e-8.
  - For runs of 1e-4, 3e-4 and 1e-3 m and `turn` from 1e-9 to 1e-5, `walk_pieces` says `Stays` and all five members read say `Stays`.
  - `between` on the head says `Undecided`, at `Interval` and at `Sym<Interval>`.
  - At `turn` 1e-10 the head answers too. At 3e-3 m from 1e-9 up, neither answers.
- **Drawn boxes:** 5,000 on each of two seeds.
  - At `Sym<Interval>`, 8 lost on each seed (5 `Stays` and 3 `Leaves`, then 2 and 6). In exchange 315 and 341 are won.
  - At `Interval`, 7 and 5 lost.
  - At `f64`, none lost.
  - Every lost case I read tilts the plane through level.
- **What it contradicts:**
  - The body's "A box about the level pose reads as its members do", and the row named `a_box_about_the_parallel_pose_reads_as_its_members_do`. That row's runs are 0.1 rad and longer, so it does not see this.
  - The body compares boxes only with the plain-difference form (3,016 against 3,014, and so on), never with the walk. "Every definite answer of the walk stands" is shown at `f64` only.
- **Reach:** a run this close to a tilting plane usually lies on a coplanar face, whose own plane-against-plane reading is probably undecided too. That is inference; I built no such document (unsure).

**MINOR 2. The tracker's "Done" line is narrowed in the direction of MINOR 1.** DEMONSTRATED (the diff), sure.
- `a-run-between-two-ends-is-halved-over-a-box-until-memory-runs-out.md` said "no pair that **either** walk settles today is lost". It now says "**the** walk", meaning `conic_distance::walk`.
- The run walk's half is declared done while it does lose readings, and nothing records them. The row or the PR should state the loss.

**MINOR 3. Three mutants of mine pass all of the PR's rows.** DEMONSTRATED, sure. All mutants were tried at ε 1e-9.
- **The clamp of `half` at π removed.** No row has a run of more than one turn; `Pose::drawn` stops at TAU. My dips row turns it red.
- **`along` handed the second semi-diameter negated.** The PR's rows either call `at_the_crests` directly with the right pair, or go through `between` on poses whose second component is zero. Within `curve_face` and `curve_pair` only `curve_pair::arc_held_rows::two_arc_held_ellipses_through_one_point_meet` catches it.
- **The crests' diagnosis given before the middle's.** The doc promises "the middle's before theirs", and no row checks it.
- Red as they should be:
  - the two half-angle spellings swapped, or one always taken;
  - the end's rise halved, or the choice made by the wave's sign alone;
  - the lowest point not read, or not allowed to say `Leaves`;
  - an all-in-gap piece read as `Stays`;
  - the dispatch sent back to the walk. Only one row catches this: `an_open_bound_stands_beside_no_answer`.

**NOTE 4. `run_within_reading` is a public door that now has an unstated precondition.** BY-INSPECTION, likely.
- It takes any `dist` with any `rho`. `Unbounded` with a conic now reads the wave off the normal at one point, which is right only if `dist` is affine.
- No caller outside `carrier_distance.rs` exists in `crates`, `demos` or `tools`, so nothing is wrong today.

## The claims, one by one

1. **The two spellings hold.** I derived the form afresh and it agrees.
   - A Python copy of the arithmetic was compared at 70 digits on 150,000 draws: radii 1e-3 to 1e9, axis ratio down to 1e-6, tilt from none to square, half runs from 1e-15 to past a turn, middles at crest, trough and quarter turn, and components set to zero.
   - The worst error is 4.2e-16 of swing times half run, so it does not go with the radius.
   - `along`'s callers all sort the run, so one given backwards reads right.
2. **Holds.** 60,000 runs per pass that dip across or have their far point at an end, up to three turns, either way round, three passes at each of ε 1e-9, 1e-6 and 1.37e-12. None was wrong, and none disagreed with a definite walk.
3. **Sound, but see MINOR 1.**
   - 3,000 boxes a pass moving height, tilt, size, centre, root or end, one or two at once. Read by `between` and `run_reading`, at `Interval` and `Sym<Interval>`.
   - Each definite answer was compared with 9 members, whole records included. There was no mismatch, and no box was answered where a member was undecided.
4. **Holds.** Every caller of `along` is under `recorded_run`: through `ends_then`, or directly in `between`. The equal records above bear it out.
5. **Holds today.** Only `Surface::Plane` has reach `Unbounded`, and `run_on_plane` is the one other source; its distance is affine. See NOTE 4 for the door.
6. **Nothing is dearer.** Head against the same build with the dispatch switched back to the walk, which is not main's own tree:

| body | pieces read, walk → head | time, walk → head |
|---|---|---|
| plate with 8 rods across its side, `f64` | 2,336 → 384 | 147–160 → 144–151 ms |
| 4 rods, one leaf ±1e-3 | 870 → 260 | 4.83–4.99 → 4.81–4.87 s |
| one rod standing proud, 8 leaves | 1,044 → 312 | 15.3 → 15.0 s |

7. **Documents agree on both sides.**
   - A rod and plate flush on a top that moves ±1e-3 certify in one leaf, cut and union. Members at ±1e-3, 0 and 1e-10 all give 8 faces and 18 edges.
   - A rim that leaves the face at some members certifies at ±1e-10. It is refused at ±1e-9, and at ±1e-3 in all 8 leaves.
   - A rim slid within the face is refused in 11 s.
   - Every drive ended, with the same outcome either way.
   - I could not author the leaning-face and turned-rod documents in this API, so no document tilts a face.
8. See MINOR 3. I did not re-run the author's ten mutants as a set; several of mine coincide with them.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 only in passing. Q8: I read about 1,900 of `carrier_distance.rs`'s 2,431 lines, not to the end.

- **Q1, sure. This is a second home for a conic's extent over a run.**
  - `geom::curves::boxes::ArcWindow` calls itself "The extremum of an arc along one direction — the one home of it". `conic.rs`'s `offset_extent` reads the same thing about an anchor, through the same `over_anchor`.
  - `at_the_crests` re-derives crest, end and the crest-in-run choice in `geom-brep`, and neither its doc nor the PR body mentions them.
  - `work/pcert/harmonic-range-and-harmonic-span-box-are-two-ranges-of-one-harmonic.md` already tracks this class and names `ArcWindow::extent` as the candidate home. This adds one more and is not listed there.
  - There is a real reason to differ. `ArcWindow`'s cosine test can misplace the crest by a rounding of the radius, and the half-angle test cannot. That reason is written nowhere, and it suggests the better test belongs in `geom`.
- **Q1/Q7, likely.** `over_anchor` was made public for one outside caller, which then rebuilds around it what `offset_crests` and `offset_extent` do.
- **Q4, sure. Docs in `carrier_distance.rs` that this change made stale:**
  - `EndRunRead::At` ("a run piece's middle") and `EndRunRead::Throughout` ("Zero where every piece is decided on it");
  - `Between::Undecided`, whose list of diagnoses has no conic's;
  - `run_within_reading` ("read three ways on its pieces", "read on its pieces too");
  - `run_on_curve` ("in `JOIN_BUDGET` pieces"), where a conic against a plane no longer uses that budget.
- **Q2, likely.** The doc of `at_the_crests` is about 30 lines of argument. The half-angle derivation is given there and again inline. The argument for why the open bound may stand aside is an inline comment that rests on `recorded_run` being above it, which nothing enforces.
- **Q2, unsure.** "A plane is told by its reach" uses `Unbounded` as a type tag. A surface kind or an explicit variant would say it.
- **Q3, sure.** `a_conics_run_over_a_box_answers_for_every_member` says "most poses still answer" and asserts `answered > 0`. Going undecided always passes, so a reading that got far looser would stay green. This is the hole MINOR 1 went through.
- **Q3, likely.** `a_far_arcs_run_reads_as_its_points_do` ends in the same weak `decided > 0`.
- **Q5, likely.** `along` takes `most`, and for a conic on a plane ignores it without saying so.

## Ran, and only read

- **Ran:**
  - the PR's seven rows and `run_question_rows` at the three ε, three times each;
  - all of `curve_face` at 1e-9 (671 passed), with my switchable-mutant build at its default;
  - eleven mutants, my own rows, the Python check, and the document probe in release;
  - `work.py lint`: ok, one warning that is not this PR's.
- **Only read:** the callers in `topo`, `ArcWindow` and `offset_extent`, and the two tracker rows. I did not re-measure the ball-and-tube timings, read `docs/ERROR-DESIGN.md` or `geom-core/README.md` beyond a search, or run clippy, the gates or any whole suite.
- The PR had no comments when I read it.

## Kept, not pushed

Commits in `/home/user/rv-11963`, detached on the frozen head:
- `f02c75d1ae7`: `crates/geom-brep/src/curve_face/crest_review_rows.rs`, four rows. Two are red on this head by design, as they show MINOR 1: `a_plane_hinged_at_an_arc_holds_it_over_a_box_about_level` and `what_the_walk_settles_the_crests_settle`. The other two are green and worth taking: `a_run_that_dips_reads_as_its_points_do` and `a_box_answers_as_its_members_do_whole_records`. I did not time either against the 0.25 s bar.
- `1fc2053db4b`: `review-probes/11963/`, the 70-digit check and the document probe. The mutant switch is not committed; the probe source needs its `READ` counters to compile.
