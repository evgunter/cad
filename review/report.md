# Review of PR 10340, "Two curve spans that stand apart are read apart"

Head `ea3e6f9efd`, merge base `b28cc627a4`. Lines are at that head.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 3 MINOR, 6 NOTE. I found no pair that meets, or stands in the band's gap, which the stage reads apart. The three MINORs are about the record and the scope of two claims, and none makes an answer wrong. My mutants and the line-line comparison with main never ran (no build slot in about 96 minutes of queueing), so claims 8 and 9 rest on reading.

The author's claim that the stage's code is the same as at `f5d63dee5c` holds: the diff of `pose.rs` between the two heads has only comment lines, and `cover.rs` and `extent.rs` do not change. DEMONSTRATED.

## Findings

### MINOR

**M1. A stage that does not answer does leave readings on the log, escalations among them.** `curve_pair/pose.rs:2287` (`held`), against the docs at `:193` ("leaves nothing on the log") and the PR body. DEMONSTRATED, sure.
`held` calls `foot`, which on an ellipse settles through the run's admission and logs `geom::FootRead::On`. Only the last comparison goes through `first_road`. Over 3,000 random pairs at `f64`, the stage did not answer 1,713, and 511 to 514 of those carried more on the log than with the stage off: 1,222 extra `FootRead::On` verdicts, and 18 extra `FootRead::On` *escalations* on 13 pairs. `Interval` is alike (515 pairs, 18 escalations on 12). No other predicate was extra. By reading, these are the same four end feet that `end_candidates` has just taken, so each should be a second copy of a reading already there; I did not run the check of that. It means the log claim is false, the same foot searches run twice, and the record's length depends on how many bounds were tried, which can part an `f64` record from a box's. Nothing in the new rows opens a `Bracket`, so no row can see it.

**M2. `f64` and `Interval` disagree on `shared` for two apart arcs of one stored circle, where both decide.** `pose.rs:2327` (`decides_one_curve`). DEMONSTRATED, sure.
One circle, spans `(0, 1)` and `(3, 4)`, stepped in radius at each band. The one-curve reading's own charge grows with the radius until `Interval`'s enclosure reaches the gap while `f64` still reads zero:

| ε | radius | `f64` | `Interval` | `Interval`, stage off |
|---|---|---|---|---|
| 1e-6 | 2.66e8 | `shared` | no `shared` | refused |
| 1e-9 | 2.66e5 | `shared` | no `shared` | refused |
| 1e-12 | 266 | `shared` | no `shared` | refused |

From 2.82e5 (at 1e-9; 282 m at 1e-12) both lanes say `shared: None` of two arcs of the identical stored circle, where both refused before. "No meeting" is right each time. What is wrong is the claim that a pair on one curve still says so, and the claim that the lanes agree. The module docs' narrower wording ("that the one-curve reading *decides* are one curve") is accurate. Neither limit is stated or pinned.

**M3. Where the one-curve reading is in the gap, the stage's answer rests on it and the log does not show it.** `pose.rs:2324-2332`. DEMONSTRATED for the record, likely for the weight.
In 18 of 1,287 answered pairs (`f64`; 18 at `Interval` too) the run with the stage off escalated on `OneCurve`. With the stage on, the answer is `shared: None` and the log holds `SpanClear` alone. The bound does prove the spans apart by itself, but `shared: None` instead of `Some` was picked by that dropped reading. The doc's "where it is not the stage answers from its own bounds" is true of the meeting and not of `shared`. The spec asks for this answer, so the point is only that the record should not look unconditional.

### NOTE

- **N1. The marker's class covers a conic, and half of the charge can be a line's.** `pose.rs:2278`. The reason reads "a conic read from its far centre", and the charge also takes a line's `|t₀| + |t₁|`. A line's distant parameter origin is not what the far-centre row will mend, so the marker cannot go when that row closes. BY-INSPECTION, sure.
- **N2. The charge does not cover the box coordinates' rounding, and the docs could say so.** With carriers of centimetres near coordinates of 900 m, an uncharged bound passed the exact distance by up to about 3e-13, far more than its charge. That is under the run's admission floor (1.8e-12), which is where the design puts it. DEMONSTRATED, sure; no defect.
- **N3. The README is wider than the code.** `crates/geom-brep/README.md:398` says that "the pose of two closed-form curves reads it". Two lines do not: the stage runs only where a side is a conic, as the module docs say. BY-INSPECTION, sure.
- **N4. The concentric arm of `coplanar_circles` may no longer be reachable at `f64`.** The PR body says the stage reaches every such pair first. The arm stays, now giving `Pose::Apart`, and no row reaches it on purpose. BY-INSPECTION, likely.
- **N5. The charge is also taken at `Interval`**, which the README says carries its own rounding. It only makes the stage answer less, and `one_curve_gap` does the same. BY-INSPECTION, sure.
- **N6. In my search `meet` said "no meeting" of 2 pairs whose drawn points are in or near the gap.** ε = 1e-12, distance 0.5ε (`Interval` only) and 2ε (both lanes), out of 117,182 pairs. My placement error there is up to 0.8ε. The stage needs a bound past 10ε, and no bound that I saw passed the distance by more than 4.2e-13, so this is very probably the older arms' reading. I did not get to run those two with the stage off, so it is not attributed. DEMONSTRATED as seen; cause unsure.

## The claims

1. **No meeting or gap pair reads apart: held.** My own generator (`review_n6_rows::n6_search`): lines, circles and ellipses, aspect to 1e-4, ellipses held on their arc, seam wraps, whole and nearly whole turns, spans down to nanometres, spans ending at the shared point, line origins far off, centres to 900 m, semi-axes to 1e5, tilts from 1e-12, nearly equal carriers. 120,120 pairs drawn at ε 1e-6, 1e-9 and 1e-12, `f64` and `Interval`, both orders, less 2,880 skipped for poor placement. None at a distance surely within the zero read as no meeting. See N6 for the two beside it. **Limit:** `Ok` with one shared point says little about a second meeting elsewhere.
2. **Every bound is a true lower bound: held.** Same runs: 17 bounds in 117,182 pairs passed the drawn distance plus a tight placement allowance; the 10 that were printed did so by at most 4.2e-13, which is the coordinates' rounding (N2). The exact check in claim 3 found none past the charge and the coordinates' share. By reading: `range_about` is about the other span's whole circle or line; a zero direction normalizes to NaN, and a NaN bound does not answer; a foot off the span is clamped to it. I did not feed infinities.
3. **The charge is enough: held. Legitimate: mostly** (N1, N5). 23,781 near pairs with sizes from 1 to 1e9 m, each distance solved at 45 digits (`review/exact.py`; any two points on the stated spans bound the distance from above, so a miss in the solver can only hide nothing). The worst overshoot was 3.33 half ulps of the terms with the coordinates counted in; the charge is 16. The author's 5.3 is on terms alone. Could it need none? In principle yes: `near − r` cancels two radius-sized numbers, and a reading from a point of the arc would not. That needs a new cover reading and a circle held on its arc, so the marker is fair for now.
4. **Every moved verdict was a refusal: held on my population too.** 3,000 pairs, stage on and off, each lane: 384 (`f64`) and 402 (`Interval`) refusals became "no meeting", and no other answer changed. **What the author's comparison cannot see:** it calls two runs equal when they agree, so an error that both share passes, and it does not judge the 113 new answers against a truth. The searches do that, and not the comparison. It also ran on an earlier head, with the same stage code.
5. **An answer about one curve is left alone: held where the reading decides, broken as stated** (M2). No pair that read `shared` with the stage off changed.
6. **The log is honest: broken** (M1, M3). The part that holds: `SpanClear` was on the log exactly once in each answered pair, and never as an escalation.
7. **Order and lanes: lanes broken for `shared`** (M2). **Order: not settled.** 6 of 3,000 pairs at `Interval` and 2 at `f64` answered in one order and refused in the other; one of them was refused against "no meeting", and I did not get to run it with the stage off. No pair gave two different answers. The bounds themselves are the same set in either order, by reading.
8. **The router's split changed nothing: held by reading only.** `screened` then `route` decide the same margins in the same order for two lines. A digest test against main is written, and main's side never ran.
9. **The rows can go red: not settled.** 20 mutants are written and none ran. By reading: the seven witnesses, the 0.98/1.02 pair and the two direction rows each depend on their bound. The re-posed rows assert `left_by_the_stage`, or that a candidate with a bound exists, so they cannot quietly stop reaching their code. The count 936: the row judges each answer against its truth before it counts, and I did not run it, as it is in the slow set.
10. **Removing `Pose::Concentric` lost nothing: held.** By search: its one reader treated it as `Apart`, and no crate names it.
11. **The README sentence: held but for N3.** It is principle first and today's means are marked. Its history is right: `a94b23380e` did drop the rule. The *Not yet* agrees with the code (`about` gives `None` for an ellipse). I did not run the filed row's witness or its counts.

## Spec deviations

Reported by the PR: the directions, beyond the spec's one bound; the charge, against "as the other screens"; the two named rows, one not moved and one not fixed. Each is an improvement or is argued well enough.

Not reported: the seven witnesses are in `spans_apart_rows` and not in `meet_rows` (harmless); the ellipse row's "on the touch" half checks only that it refuses, not on which row, which "Done when" asks to be named. The spec's announcement stands on CPAIR's and ONECOPY's logs already, by the orchestrator.

## Rubric

- **Idiom and structure: 4.** The bounds are one small lazy chain and `apart_from_the_log` is one door. The repeated end feet are the blemish.
- **Test quality: 4.** Strong on witnesses, on both lanes and orders, and on an exact oracle for the charge. Nothing pins the log or the one-curve edge.
- **Honesty of docs and comments: 4.** Limits are stated and filed with a witness. The log sentence is false.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The first two matter most.

- **The end feet are computed twice** (`pose.rs:2287-2299` and `end_candidates`, `:1207`; Q1). The same foot of the same end, with the same seed and band, is searched for the candidates and again for the directions. This is the cause of M1. Look for the same shape wherever the pose takes a foot after the ends were read. *sure*
- **`decides_one_curve` reads ahead a question that is asked again 60 lines on** (`:2327`; Q1, Q7). The order of two arms is held by a peek whose record is dropped, and a paragraph explains why that is right. A reading taken once and passed down would need no explanation. *likely*
- **The `bare-rounding: far-centre` reason is now the same sentence at some ten sites** (Q2). It says nothing of what each charges, which is how a line's terms came under it. *likely*
- **`apart_from_the_log`'s `expect` reason names two callers** (`:2009`; Q2), kept in step by hand; a third caller makes it false in silence. *sure*
- **`left_by_the_stage` restates the stage's threshold** in a test (`spans_apart_rows.rs`; Q1): it compares with `escalate()` where the stage calls `decide`. If the two part, five rows guard the wrong thing. *likely*
- **Two assertions are weak** (Q3): `met > 0` in `no_pair_that_shares_a_point_is_read_apart` passes with one answered pair, so a pose that refused nearly everything would stay green; `near > 0` in its neighbour likewise. *sure*
- **"Red where…" in the re-posed needle row** (`order_rows.rs`; Q3): the poses changed (5 rad of span) and the sentence was carried over. I could not confirm that it still goes red. *unsure*
- **The module docs are longer than the stage they describe**, and the paragraph on why one bound at a time tells of a design that was not taken. *unsure*
- **87 of 973 and 135 of 941 in the filed row, and 5.3 in the pinned row's comment, are measurements with nothing that takes them again** (Q6). Nothing computes with the first two. *likely*

## What I ran, and what I did not

**Ran**, at the head plus a test-only switch that turns the stage off: `n6_search` (two seeds of 60,000 and one of 3,000 pairs; the two large runs end red, on the tight placement allowance described under claim 2 alone), `n6_on_off` (3,000, and again with the log tallied), `n6_one_circle`, `n6_dump` with the 45-digit check (24,000 and more pairs drawn), and the crate's fast `curve_pair` rows: 399 passed, 1 ignored. Also `work.py lint` and the bare-rounding gate, both green.

**Cut short.** The machine's one build slot was held by others, and I was asked to finish. Written but never compiled, in `review/unrun-mutants-and-probes.patch` with `review/mut.sh` to drive it: 20 mutants, the stage-off look at N6 and at the order differences, the filed witness, two lines apart, and whether the extra escalations are copies. Main's side of the line-line digest did not run either.

**Not run**: the slow set, any other crate, the bands other than the default for the crate's own rows, clippy.

**Isolation.** I opened no other review's branch and no PR comments. One `git log --all -S` over the README, stopped before it printed anything, did walk every fetched branch. This review's probes are on this branch only.
