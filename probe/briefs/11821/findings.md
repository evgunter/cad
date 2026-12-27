# Review of PR 11821 at `3686c85e8c4b8b4e458098b1d661a1c45a3d0905`

## Verdict: APPROVE-WITH-FIXES

I found no pair that touches along a curve, or may at a member of a box, answered clear. That held at the geometry functions and at the glue door, in both operand orders. There is no MAJOR. The fixes:
- rows for one arm at the glue door and for the rod's foot (MINOR 1);
- the body's claim about `f64` refusals (MINOR 2);
- a false sentence in a doc (MINOR 3).

Probes: `review/a-torus-beside-a-carrier-of-another-axis` at `7ed4601dcdb` (`crates/geom-brep/tests/rv/main.rs`, `crates/sweep/tests/rv/main.rs`, and a mode switch in the sources). "Main" below is that switch, which turns off the PR's new answers. It is not a second checkout of main.

## Findings

### MAJOR
None.

### MINOR

**1. Two wrong versions of the new code pass all 12 of the PR's rows in the two files that I ran.** DEMONSTRATED, sure.
- **The door's `Ok(false)` arm** (`crates/topo/src/boolean/mod.rs:11387-11391`). I made `Ok(false)` from `tangent_nowhere` answer `NotTangent`. Every row stays green. But two like rings (1, 0.25), one moved by 2 along x, share a tube circle and touch along it, and the door then answers `Clear` with an empty record. This arm keeps a touch along a curve on the record, and only the geometry function below it has a row.
- **The rod's foot** (`crates/geom-brep/src/pair_section/torus.rs:1150` ff.). I read the rod at its stored origin instead of its point nearest the ring's centre. Every row stays green. My hunt then finds rods that run down the tube answered clear, at boxes of 3e-14 and 3e-9. In the PR's rod fixtures the stored origin seems to be the foot already (that cause is by inspection).
- A third version survives too: a cone's apex on the torus answered clear in `tangent_nowhere`. My hunt does not show it wrong, so I report only that no row covers the arm.
- Limit: I ran the mutants against `no_tangent_curve_is_an_answer_only_where_a_pose_is_decided.rs` and `a_booleans_searches_name_what_stands.rs`. I did not run them against topo's own suite or the editor-core rows.

**2. Some `f64` refusals change their name, and the body says that none do.** DEMONSTRATED, sure.
- The body says that all 1,308 results are equal, "refusals included", and that the PR "changes … no finding". `shown_off_every_tube_circle` returns before `coaxial_circle_typed` (`mod.rs:11369`), and that call could refuse on main.
- Of 588 results beside a touch on the ring's equator, 99 differ. All 99 are refused on both sides.
- **Gap in band.** Examples are a ball or rod of radius 1.25 outside ring (1, 0.25), gap 2 to 5 ε either way, and a ball of 0.3 in the hole. Main says `Escalated(TangentLocus)` with the gap's margin. The head says `Escalated(VertexOnCurvedFace)` or `CurvedPierceEscalated`.
- **Sweep spent.** A rod of 0.75 in the hole, 2e-8 off the axis: main says `TangencyUnsupported`, the head says `GermSectionUnbuilt`.
- **Nothing goes from refused to built.** I looked for that where no edge or vertex could catch it: balls of five radii touching inside both faces, gaps from −20 to 20 ε. All 520 results are equal.
- So this is not a soundness fault. The statement is false, and the refusal no longer names the touch.

**3. "The record holds the answer alone" is false for two rings.** DEMONSTRATED, sure (`torus.rs:1215`).
- `tangent_nowhere` can answer `Ok(true)` and leave an escalation on the record. The pair's gap is swept from one core, which escalates, and then from the other, which decides.
- One case: ring (40, 38) against ring (12.17, 5.90), boxes of 1e-9, 1e-6 and 1e-4.
- At the door the clear pair is then recorded `Undecided`. This happened to 8 of 250 clear box pairs, cones among them (`AxesTilt`, `SmallerBall`). My door probe does not ask first whether the boxes meet, so 8 in 250 is not a rate for real unions.
- It costs no certificate that I could find. I compared 483 whole unions over boxes: every outcome is the same, and all 65 with no escalation on main have none here. The rest often carry 1 to 4 more. All 483 refuse over the box on both sides, so none is a union that certifies.
- By inspection (likely), the section door already leaves the same escalation on main.
- It matters for the next PR: "clear" from this function does not mean that the pair is clean on the record.

### NOTE

**4. An undecided gap costs far more than the body's table shows.** DEMONSTRATED, sure. For two like rings near one tube circle, over boxes of 1e-6 and 1e-3, the sweep runs out of cells. `tangent_nowhere` takes 0.57 to 1.0 s a pair; the coaxial reading alone takes about 0.1 ms. The section door pays the same again. The P2 row covers the double read, but the body's table has no pair of this kind.

**5. The rod's lean is levered over the whole ring's ball, not over where the two faces meet.** DEMONSTRATED for the numbers, sure; that it matters, unsure. On a ring of R = 1000, a rod down the tube is ruled out at a lean of 1e-11, where a metre of pipe parts by 1e-11, far under ε. The answer is exact for the carriers, and `axis_pose` uses the same lever. A quarter elbow and a whole ring against their own pipe, leans 0 to 1e-2, gave 264 `f64` results, none different.

**6. The census still leaves unread some of what the coaxial reading answers `NoCurve`.** BY INSPECTION, likely. `CandidateRead: From<RestTangent>` turns `NoLocus` into unread (`coaxial_pair_at_rest`, `mod.rs:11036`). This predates the PR, but it will count once a drive asks.

## The eight claims

| Claim | Result |
|---|---|
| 1. Three conditions necessary, no other curve | Holds. The argument checks by hand; the hunt over eight kinds of touch along a curve gave no clear answer over one. |
| 2. Margins | Hold: exactly on the touch never clear, in band undecided. See note 5 for the lean. |
| 3. `FootOffAxis` excludes a coaxial reading | Holds. By inspection it reads the same offset; no coaxial touch was ruled out in the hunt. |
| 4. `Transverse` means tangent nowhere | Holds. Gaps tuned to critical values with an independent `f64` oracle: at 0 to 0.9 ε unread, 3 and 8 ε undecided, 30 ε clear. |
| 5. Box against members | Holds. No clear box whose member disagreed in word or record; no difference by operand order. Exception: the leftover escalations of finding 3. |
| 6. No other reader changed | Holds, by inspection. |
| 7. No `f64` change | No body changed. Refusal names do (finding 2). |
| 8. Rows can fail | Mostly. Dropping the height, or taking an undecided condition as failed, turns rows red. Finding 1 lists what does not. |

## Style

Questions exercised: Q1, Q2, Q4, Q5, Q7. Q3 gave nothing. **The two that matter most are S1 and S2.**

**S1. Three enums say nearly the same thing (Q1).** `crates/geom-brep/src/pair_section/coaxial.rs:68` and `:351`. `CoaxialRead` has `Along / NoCurve / OffAxis / Unread` and `Axes` has `One / Apart / Nowhere / Unsaid`, beside the poses' own stances. `off_axis()` (`:383`) returns `Axes::Unsaid`, while `of_no_axis()` (`:388`) returns `Axes::Apart`, which becomes `CoaxialRead::OffAxis`. So the function called `off_axis` is the one that does not lead to `OffAxis`. Sure.

**S2. One question is answered in three places, and the caller has to know the order (Q1, Q7).** Whether a pair touches along no curve is answered by `shown_off_every_tube_circle`, by `coaxial_tangent`, and by `tangent_nowhere`. The first returns a `bool` and leaves nothing on the record; the last returns a `Result<bool>` and may leave an escalation. Both record under one predicate, `TorusPairRead::NoCurve`. The early exit stands in `verify_distinct` (`mod.rs:11369`), not with the reading that it shortens, so another caller of `coaxial_circle` does not get it. Sure.

**S3. Docs at the door no longer describe it (Q4, Q5).** `glue::distinct` comments its `Unsupported` arm "No reading of the pair's kinds is built in this pose" (`crates/topo/src/boolean/glue.rs:552`), and `TangencyFailure::Unsupported` says much the same (`mod.rs:10314-10316`). The arm now also means a gap that closed, one left undecided, and a sweep that ran out. `Refused` is documented as covering an in-band margin, but `Err(_)` at `mod.rs:11390` sends one to `Unsupported`. Sure.

**S4. Long docs (Q2).** The doc of `shown_off_every_tube_circle` (`torus.rs`, above `:1150`) is about as long as its body and holds the whole proof. One doc line in `a_booleans_searches_name_what_stands.rs:264` is left unwrapped. Likely.

**S5. A guard arm that ignores what it matches (Q1).** `coaxial_tangent` has `_ if alone` between arms that match on `Axes` (`coaxial.rs:218`), and `by_gap` has `_ if on_axis` first in a match on the gap (`:372`). The reader has to take the order of the arms as part of the meaning. Unsure.

The class: a new answer was added beside the existing reading each time, so the names, the record's rules and the docs around it did not move together.

## What I ran, and what I only read

**Ran**, all at the default ε:
- Geometry: tuned gaps, touches along a curve over boxes (five seeds), records of clear pairs, the cost of an undecided gap.
- Glue door: whole records, box against members, both orders.
- Whole unions over boxes, main against head: 483.
- `f64` Booleans, main against head: 520 inside both faces, 588 on the equator, 264 leaning pipes, 192 drawn.
- Five mutants, plus the switch to main's behaviour.
- The PR's rows in the two files named in finding 1: all 12 pass at the head.

**The drawn `f64` family is thin.** Only 16 of 60 batches finished inside 45 s each, so the slow pairs are missing from it. None of its 192 results differ.

**Only read:** the callers behind claim 6, the section door, the census, and the tracker rows.

**Did not run:** any whole suite, any ε but the default, the editor-core rows, clippy, `scripts/gates`, or the body's table of certified leaves and its timings. So I did not meet either of the known reds.

The worktree and the target directory are left in place.

# Decisions of the orchestrator (2026-12-27)

**The verdict is taken: approve with fixes.** After the fix pass I read the delta myself; no second review.

| Finding | Decision |
|---|---|
| MINOR 1, rows | TAKEN, two rows: the door's `Ok(false)` arm (two like rings, one moved by 2 along x, sharing a tube circle: the door answers unread and its record says so, whole records, both operand orders), and a rod whose stored origin is far along its axis from the ring's centre, running down the tube. Each seen red under the reviewer's version. The cone's apex on the ring: a row if it is a few lines, else say in the arm's doc why it is no answer |
| MINOR 2, the body | TAKEN as text: at `f64` 99 of 588 poses beside a touch on the equator refuse by another name, none turns from refused to built. A ball or a rod beside a ring's equator touches it at a point, so "along no curve" is the right answer there, and the refusal then names what stops the build next. Say that |
| MINOR 3, an escalation left beside an answer | TAKEN in the code and not in the doc. The two cores are two ways to one answer, and either's decision holds for every member of the box. So the sweep from the first core leaves nothing where the second decides, and both leave what they left open where neither does (`read_in_turn`, or as the ladder's `climb_any` does it). The section door takes the same reader, so it gains by the same change: say what moves there. Row: ring (40, 38) against ring (12.17, 5.90) over 1e-6, whole record against three members |
| NOTE 4, cost | One line in the P2 row on the double read, with the two rings' 0.57 to 1.0 s |
| NOTE 5, the lever | No change: exact for the carriers, no result differs |
| NOTE 6, the census leaves `NoLocus` unread | Goes with PR 2 (`open_question`), where it starts to count. Look there first: if a pair of `NoLocus` stops a drive that certifies today, it is answered in that PR |
| S1, names | TAKEN: one name for one thing. `Axes::Apart` is what `CoaxialRead::OffAxis` says; `off_axis()` and `of_no_axis()` are renamed by what they return |
| S2, one question in three places | TAKEN as far as one function goes: geom-brep has one door for "does this pair touch along no curve", which holds the order (the free exit, the coaxial reading, the gap) and what each leaves on the record, and `verify_distinct` calls that. If the coaxial reading's locus makes that a worse shape, stop and say so in five lines |
| S3, docs at the door | TAKEN: `glue::distinct`'s arm, `TangencyFailure::Unsupported`, `Refused` |
| S4 | TAKEN: the proof once and shorter; the unwrapped lines |
| S5 | Only if the change for S2 touches it |
