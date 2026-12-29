# Review of PR 12102, "A shell follows a slanted hole's thin loop past its tip"

Head 89fc97e9be3, merge base c3a7f01e8a2. Lengths in mm, angles in rad unless in degrees. The rod's radius is 10.

## Verdict: NOT-MERGEABLE-AS-IS

The code is sound and a large gain, and no code change is needed to merge. What blocks is one red row with a wrong sign, and text that says "no body is known" where I have bodies.

- 786 poses of my own, natively: 762 shells exist by my closed-form oracle, 753 build to their closed volumes, and 9 refuse falsely. None builds a wrong body.
- Against the merge base, over 500 of them: 117 build that did not, and none is lost.
- 24 more poses do not exist by the oracle. All refuse, for the true reason.

## Findings

**MAJOR 1. `shell_pipe_tee::a_loop_of_many_corners_is_told_by_their_order` is red, and the row is wrong, not the code.** DEMONSTRATED, sure.
- Red on hosted 52432082749 and on my own run 52432895924, with `MovedEdgesMeet`.
- With `off: -0.001` the run's seam at 0.009 rad stands at y = +0.09. The old hole covers y in [-2, 0], so the seam is clear of it. The moved hole covers [-4.5, 2.5], so the seam (then y = 0.07) has run into it. The shell in the row's sense does not exist, and `MovedEdgesMeet` is the right refusal.
- With `off: +0.001` the seam crosses the loop before and after, the order is kept (least gap 0.28 rad), and the body shells to its closed volume (relative 8e-11). That is probably the pose the survey ran. I ran it in my probe, whose rod is shorter, and not as the row.
- **The corner order is needed.** Mutant "facing rule alone, on a loop of any number of corners" (the one the author had not run): the `+0.001` body then refuses `MovedCornersPass`, falsely. A random body does too: through, 10.602 deg, r 1.0956, off -3.1559, seams (4,2) from 1.8743 and 5.9601, t 2.4646. So with the sign mended the row goes red under that mutant. As written it guards nothing.
- The row it replaced (39.7 deg, off 5.93, seams (3,2)) shells with and without the order, so restoring that one would not do.
- Until this is mended, cause 2 has no working row, and the tracker's "one row a cause" is not met.

**MINOR 1. Bodies do reach the "ball cut the loop open" gap, which the PR says none is known to do.** DEMONSTRATED, sure. All refuse alike at the merge base, so this is no regression. Each exists: read over a ball of three radii (mutant 12, or 13 for the fourth) it builds to its closed volume and passes tier 3.

| Body | t | Refusal at head |
|---|---|---|
| blind to the axis, 21.9 deg, r 1.26, on axis, hole seams (1) from 1.11, run (2) from 0.9 | 1.96 | `MovedCornersPass` |
| through, 15.002 deg, r 0.9774, off -6.7925, (2,2) from 1.9995 / 5.9295 | 0.9804 | `MovedCornersPass` |
| through, 19.371 deg, r 2.3543, off 6.8057, (2,3) from 3.6130 / 4.8230 | 0.3624 | `MovedCornersPass` |
| through, 13.861 deg, r 2.5704, off -4.5402, (2,2) from 5.1338 / 0.0211 | 0.21 | `VertexDisagreement`, 1.86 mm |

- In each the carrier has no period: the ball cut the loop. The first is a loop with ONE corner, an edge that is its whole loop, so "two corners of a face past each other" is plainly false. A one-seam hole is what a full revolve makes. 5 of my 9 false refusals have one corner.
- The fourth shells at 0.1, 0.15, 0.18, 0.25, 0.3, 0.6 and 1.0 and refuses at 0.05 and 0.21, so "There is no way through yet" is false there: a slightly thinner or thicker wall is a way.
- The balls of 2 and 4 radii that e57dac3cb2f took out ("changed none of 605 bodies") are what these need. My mutant is like them, not the same code. `VertexDisagreement` needs more: `end_at_corners` returns `read_ends`' error before `over_a_wider_ball` is asked.
- To change: the PR body, the new tracker row ("no body is known to reach it", its evidence, its P3), and the comment on `corners_in_order`. By work/README.md (Priority) a disclosed gap is at least P1 by default, and the P3 rested on nobody reaching it.

**MINOR 2. A body reaches the final containment, against the doc of `the_door_holds_an_edge_no_second_reading_serves_to_its_ball`.** DEMONSTRATED, sure.
- Through, 13.247 deg, r 2.9054, off 6.5854, seams (2,1) from 2.8301 / 0.7654, t 0.1961: `MovedEdgeOffRegion`, "There is no way through yet", at all of the poses I turned it to. With `read_over_its_span` skipped it builds to the right volume. Also at scale 100: through, 16.936 deg, r 2.3523, off 0, (1,2) from 4.4729 / 0.3251, t 0.1588.
- Cause: by trace the first reading runs forward and the second is cut open. By inspection the first was marched over the PAIR's shared ball, and the second over the edge's own (`marches.pairs = None`), which grew only to 20.8 from 19.1 mm. The edge then reads backward, and the answer is `None`. So `over_a_wider_ball` is wider than the edge's first ball, but need not be wider than the ball the loop was marched over.
- So the row's argument ("wider still, so the edge leaves it only where that reading refuses") is not how it happens. A real body can replace the planted reading.

**MINOR 3. `end_at_corners` was split out so that a row can reach it.** The PR body says so in those words. DESIGN `[simple.checks]`: "no representation, stage or decision exists only so a check can read it". With the bodies of MINOR 2 the row needs no seam. The function may still stand on its own merit, but that is then the reason to give. BY-INSPECTION, likely.

**MINOR 4. O4 and the tracker lag the code.** BY-INSPECTION, sure.
- O4 drops both *Not yet*s and says that an arc is "read again over a wider one where it leaves the first". The cut-open case is not, and is marked only in a code comment. CLAUDE.md asks for the mark beside the rule.
- O4 also says that the loop on a wall's far side has no place where both walls face as they did. `SectionSide` only asks for a cosine above 0, that is within 90 degrees. For a hole far off the axis the far loop passes too (off 6.8, r 2.35: the walls' normals are about 53 degrees apart). It is then `shown_nearest` that picks. The comments on `section_marched` and `faces_most` say the same as O4.
- `work/shell/a-shell-whose-moved-loop-is-lost-says-there-is-no-way-through.md` is untouched and open, with the 60 degree body as its example. That body now refuses `MovedCornersPass`, as the PR body reports. The row needs closing or a new example.

**NOTE 1. No body I have needs `SectionSide`.** DEMONSTRATED for these bodies only. With every component made a candidate, all 9 row poses and the first 60 of my "near" family read as at head. The unit rows may need it: my hosted run on them never started. Likely the mend for causes 4 and 5 is dropping the tangent test, with the nearest component doing the work.

**NOTE 2. The step-import red is not this PR's.** `a_corner_nearer_the_far_side` refuses in the import, before any shell: "whether the march ... has gone past the edge's own end is undecided", margin -8.8e-9. The same with the merge base's topo. 7 of my 200 round trips refuse in those words too, so it is a class and not one pose.

**NOTE 3.** `on_its_turn` returns at once where the first reading runs forward, so the order is then not asked. I looked for a passed seam that slips by this and found none in 22; with the order and the middles both off, `MovedEdgesMeet` still stops the two poses of `two_seams_that_pass`.

## The claims

1. **No wrong body: held.** 786 poses, 10 to 60 degrees (to 80 for wide holes), 1 to 4 seams on each wall, seams at the tip, off axis, nearly merged loops, wide, blind, tees, two holes, turned bodies, scale 100, least eps. No wrong volume, no tier 3 failure, no panic.
2. **Fell as stated, harmlessly.** Over 37 namings on loops of three corners or more the two rules differed once, on the random body of MAJOR 1; they differ on the mended 38.2 degree body as well. The order was right both times. The facing rule fails by a tie: both arcs face best at the corner they share, and the margin is 0. On two corners I found no move that fools it: on two cylinders both corners belong to one wall, so they cannot pass.
3. **Held.** 22 of 22 passing poses refuse `MovedCornersPass`, cause `Seam`. 2 of 2 whose seam enters or leaves the loop refuse `MovedEdgesMeet`.
4. **Held in effect**, with the wrong reason given (MINOR 4, NOTE 1). I did not build a loop that a thick wall has swallowed.
5. **Half fell.** It never took a second loop. It does not always find what the first missed (MINOR 2). Its size is the hull of the old edge and nine points of the new one, plus twice the slide: 1.03 to 1.6 times the first in my traces. It does not depend on eps, and scales with the body (same ratio at least eps and at scale 100).
6. **Held.** 500 poses at both: 480 build at head, 363 at the merge base, 0 lost. Both agree with the closed volumes.
7. **Not reproduced by me either, as the row describes it.** The one `VertexDisagreement` I met is a cut loop, not a parameter's start. The unit row is honest: it drives `read_ends` alone and says so.
8. **Fell**: MINOR 2 and 3.
9. **Held.** 200 round trips: 186 build to the same volumes, 7 refuse as they do natively, 7 are refused by the import (NOTE 2). The five false refusals I wrote out refuse alike.
10. **Held but for MAJOR 1.** On the row poses: no wider reading turns 18 degrees red; facing alone turns the mended 38.2 red; corners not asked turns both passing poses to `MovedEdgesMeet`, which their row rejects; one wall's cosine alone turns 18 degrees red. These sweep poses do not catch: own middle not asked, others' not asked, 4 places for 32, no containment, no `SectionSide`. The author reports unit rows for the first two and the containment.
11. **Partly**: causes 1, 4 and 5 are answered for their listed poses; cause 2 lacks its row; the new row's priority and O4 are MINOR 1 and 4.

## Deviations

- Reported: the unrun rows, the removed balls, the split for the test, cause 3.
- Silent: the stale row for the lost loop; that the row for cause 2 was replaced by one that had never run.

## Rubric

- Idiom and structure: **3**. Clear small functions, but four ways of growing a ball that do not know of each other.
- Test quality: **3**. Closed volumes and named mutants are strong; one row was committed without ever being run, and one uses a planted reading.
- Doc and comment honesty: **3**. Open about what did not run, but "no body is known" is claimed three times and is false.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. **The first two matter most.**

- **Q1, `replace_face.rs`, sure.** Four mechanisms widen a ball: `region_widths`, `past_its_reading`, `over_a_wider_ball`, and the pair's shared ball in `section_marched`. None knows what another read over, which is how a "wider" ball comes out smaller than the one that worked. The two tracker rows and the four bodies above look like one defect.
- **Q7, `OnLoop`, likely.** It holds `corners` and `Option<Middles>`. A loop not gathered whole gets both and is asked both, which the doc of `on_its_turn` does not say. Two variants of an enum would say which rule applies.
- **Q2, `the_door_holds_an_edge...`, sure.** The doc argues why no body reaches it, longer than the assertion it defends, and the argument is wrong.
- **Q7, `over_a_wider_ball`, likely.** `Err(_) => Ok(None)` drops the second reading's own refusal. The caller then reports the first's, so a `VertexDisagreement` in the second reading reads as `MovedEdgeOffRegion` (seen at 13.861 deg, t 0.05).
- **Q7, `its_own_points`, likely.** It asks `reads_whole` and then `runs_forward` again, so one question is decided twice.
- **Q5, `SectionSide`, likely.** "Faces as it did" is a cosine above 0. The name and the docs promise more than a quarter turn.
- **Q3, `faces_most`, unsure.** Nothing I ran fixes `PLACES = 32`: 4 gives the same on all 9 poses.
- **Q4, sure.** `work/cleavetail/a-unit-dot-is-decided-against-the-linear-band-with-no-lever.md` lists `SectionSense` "three times". It is now two, and `SectionSide` and `MovedArcSide` are new cosines of the same kind.
- **O4's new paragraph, `section_marched`'s doc, unsure.** The re-wrapped lines were left ragged.

## What ran

- Executed: a probe binary (`crates/step-import/examples/thin_loops_probe.rs`) built at head, at the merge base's topo, and with 13 switchable mutants; its outputs are in `review-12102/out/`. Hosted: 52432895924, 16 rows at the default eps on this head's code, 14 passed.
- Not executed: hosted run 52438721170 (topo's `pose_reach_rows` and the shell rows at least eps) waited over an hour for a slot, and I cancelled it. So no unit row and no mutant against a unit row was run by me. Nor clippy, the doc gate, tapered holes, opened shells, or meshes.
- The branch's topo carries the mutants, off unless `MUT` is set. It is not for merge.
- Isolation: no review branch or `analysis/` was opened. A script that looked for my own transcript, to count tokens, tested two others in that directory for a string and showed me nothing of them.
- Start 02:19 UTC, end 04:35 UTC, 2026-12-29.
- Tokens, up to the writing of this report: input 142, output 58,086, cache write 1,731,958, cache read 13,301,033.
