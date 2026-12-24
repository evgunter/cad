# Review of PR 10340, the spans-apart stage

Frozen head `ea3e6f9efdd1708b8205816cc341614d6f53332e`, against its merge base `b28cc627a4`. Line numbers are the frozen head's.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 3 MINOR, 7 NOTE. I found no pair whose meeting the stage drops, and no answer that it changed but a refusal. The fix to make before merging is M1: the stage writes to the k_stats log when it does not answer, which its docs and the PR body say it never does, and no row sees it.

## MINOR

**M1. A stage that does not answer leaves records on the log.** `curve_pair/pose.rs:2287-2296` (`held`, called from `beside`). DEMONSTRATED.
- `some_apart_bound` proposes four directions through `foot`. On an ellipse, `foot` ends in an admission that decides `geom::FootRead::On` on the log. Only the bound's own `decide` runs inside `first_road`, and the foot does not.
- **Failing input:** ellipse (2, 1) over (1, 2), and the line `x = 0` over (0.5, 1.5). They cross and no bound answers. The stage alone logs two `FootRead::On` verdicts (`review_k7_a_stage_that_does_not_answer_leaves_nothing_on_the_log`, red at the head).
- **How often:** in my dumps, 2,624 of 10,000 reads at ε 1e-6 and 2,784 of 10,000 at 1e-9 have extra records where the stage was silent. That is every silent reading whose log differs from the base's, and all of them have an ellipse side. The extras are `FootRead::On` alone, escalations included (66 at 1e-9). They repeat feet that `end_candidates` already read, with the same seed.
- **It also breaks "goes on the log alone"** (`pose.rs:2306`): 2,284 of the 2,880 readings that the stage answered at 1e-9 carry foot records.
- **What it costs:** how many feet are read depends on which bound answers, so the lanes' records can part. At 1e-9, 53 lane pairs have equal records at the base and unequal ones at the head, and 6 of those differ by the foot records alone. ERROR-DESIGN E6, as `scripts/gates/reader-door-catches.sh` states it, says that an attempt, abandoned or answering, leaves no step and no escalation on the node. A parted leaf is refused and not bisected. I did not drive a document to show a lost certificate.
- It contradicts `pose.rs:193`, `pose.rs:800`, and the PR body ("leaves nothing on the log").

**M2. No row holds the log's honesty.** `spans_apart_rows.rs`. DEMONSTRATED.
- With the bound decided straight on the log, not through `first_road` (mutant 13), and with `decides_one_curve` left on the log (mutant 14), every `curve_pair` row still passes. So M1 and any later slip of this kind stay green.
- Also unpinned: holding the foot to the span (mutant 3, green).

**M3. Two spans that share an end still escalate on a near touch that neither holds, and nothing says so.** `pose.rs:1864`, `pose.rs:2359`, `README.md:392-401`. DEMONSTRATED.
- The stage is skipped once an end has met. The PR body says that the guard only "saves work", which is true of what the stage could answer. But the defect that the README's rule is about remains for these pairs.
- **Failing input** (ε 1e-6 and 1e-9): ellipse (2, 1), and a circle of radius 2.590 through its point at 2.5 rad that stands 5.5 ε inside it at 0.5 rad. Each span is 0.3 rad long from the shared point. It refuses on `CoplanarSubSide`. All 24 such pairs that I built refuse, at the base and at the head.
- This is the shape of two consecutive edges of a profile. The README's *Not yet* names only the ellipse's distance, and the filed row does not cover this either. It needs a mark and a row, not code in this PR.

## NOTE

**N1. "Rounding is charged, and only here" is not so.** PR body. BY-INSPECTION. The body says that the spec's "as the pose's other screens are" is wrong because those screens charge none. The router's do: `at` is built with a hand charge (`pose.rs:1853`, marked `re-pose`) and the parallel screen subtracts `at.noise` (`pose.rs:1653`). `one_curve_gap` charges the same terms under the same marker (`pose.rs:2475`). The code follows the spec here, and the body reports a deviation that does not exist.

**N2. The `far-centre` marker covers terms that are no conic's far centre.** `pose.rs:2273-2279`. BY-INSPECTION. For a line the charged term is `|t0| + |t1|`, which the router's own site classes as `re-pose`. For an ellipse held on its arc, points are summed from the anchor, so `speed_hi` charges the size of a centre that the cover does not read from. That errs on the safe side. Neither goes away when the row that the class names is done.

**N3. The bounds are not exact inequalities at `f64` far from the origin.** `pose.rs:188-192`. DEMONSTRATED. With coordinates near 900 m the bound can pass the true distance by about 1.1e-13 m, far over the charge for small curves. At ε 1e-12, a pair 9.892e-12 apart read 1.0002e-11, past the escalation of 1e-11 (seed 13, case 5993; 4 bounds of 378,907 did this). So "never for one in the band's gap" fails by rounding at the edge. The run's admission covers it, and no meeting is at risk: the overshoot is about a hundredth of the headroom. The author's search stays within ±9 m, so it cannot see this.

**N4. The tracked row for readings outside the reader door does not know this one.** `pose.rs:2010-2015`. BY-INSPECTION. The marker cites `the-foots-gap-the-solid-rays-…`, whose text lists `first_road` for the found meeting only. The stage is a second user that parts the lanes in the way that row describes.

**N5. Coplanar circles on one centre.** `pose.rs:123-129`. BY-INSPECTION. The body says that the stage reaches every such pair first. If so, the `Radii` arm that answers `Apart` is now unreachable, and the docs still describe it as the reading that decides.

**N6. Pre-existing: `meet` can use gigabytes on one pair.** DEMONSTRATED, at the base and at the head alike. At ε 1e-12, two of my 1,400 cases (seed 5, cases 505 and 950, an ellipse pair and a circle with an ellipse) died under a 2.5 GB limit or after 50 s. Not this PR's.

**N7. The `thin_far_rows` comment was already wrong.** DEMONSTRATED. The base says 62 of the refused reads are of the corner ellipse, and I count 64 there as well as at the head. The new comment (64 of 88) is right.

## The claims

1. **No pair with a meeting or in the gap reads apart: held for meetings; in the gap, held but for N3.** My own generator (tilted planes, seams, whole turns, endless spans, arcs down to 1e-13 rad, aspect to 1e-4, arc-held ellipses, line origins to 900 m, radii 1e-6 to 1e6 m, centres to 900 m). 156,000 pairs, about 1.85 million bounds, at ε 1e-6, 1e-9 and 1e-12, in both scalars. Each bound was held under an upper bound on the distance, evaluated at `Interval`. No `Interval` bound was past it in the 60,000 pairs where I counted that lane apart.
2. **True lower bounds: held.** Read: `range_about` is asked of the other span's whole carrier, and each cover holds its span. A zero chord gives a NaN direction, which certifies nothing. The search above includes closed and almost closed arcs and ends on the other span. I did not inject a NaN or an infinity into a carrier.
3. **The charge: big enough for its terms; its class is half right.** Counting the coordinates among the terms, the worst uncharged overshoot was 7.9 half ulps of the 16. Without the charge, two rows go red. See N2 and N3. Posing the bound so that it needs no charge would need a cover read from near the arc, which waits on the row that the class names.
4. **Every moved verdict was a refusal: held.** I compared the head with the merge base itself, over 25,592 reads in both orders and both scalars. 2,027 refusals became "no meeting", 14 changed to a refusal on another row, 5,177 agreed, and no meeting or shared answer moved. The author's comparison sees only pairs that the stage answers, so it could not see M1. A wrong answer where the old reader refused would also show there only as a moved refusal, which is why claim 1 needs its own oracle.
5. **One curve is left alone: held.** No `shared` answer moved in the comparison, which draws near-equal radii. Without the guard, `spans_apart_on_one_curve_…` goes red. I did not sweep the reading's edge on its own.
6. **The log is honest: BROKEN.** M1 and M2. An answering bound is itself recorded once.
7. **Order and lanes: held.** No pair was decided differently by order or by scalar. Some refuse in one and answer in the other.
8. **The split router: held.** No line-line read changed, in its answer or its record. `screened` then `route` is the old body in the old order, and the stage is not in `line_line`.
9. **The rows can go red: mostly.** 16 mutants: 12 red, 4 green (3, 13 and 14 in M2, and the end guard, which the PR discloses). The re-posed tilted needles go red when the window is not read, and the height row when either gap height escalates. 928 to 936 is right: the same 8 reads leave the refused set and none joins it. I did not mutate the code behind `a_crossing_off_an_arcs_span_reads_no_window` or the two keel rows.
10. **`Pose::Concentric`: held.** Its one reader matched it beside `Parallel` and `Apart`.
11. **The README sentence: right in principle, and its *Not yet* is incomplete.** M3.

## Spec deviations

- Reported: the directions beside the distance from the other curve. Sound, and needed for two arcs of nearly one circle. No objection.
- Reported, but not a deviation: the rounding charge (N1).
- Not reported: the spec asks for the seven witnesses as `meet_rows` rows, and they are in a new file, which is better.
- Not reported: the spec's stage precedes the in-band readings for every pair. Here it skips a pair whose ends met (M3).

## Rubric

- **Idiom and structure: 4.** One stage, one door for its bounds, covers read by their methods and no kind matched. The feet are read a second time, outside that door.
- **Test quality: 4.** Real witnesses in both scalars and both orders, and re-posed rows that assert that they reach their code. Nothing tests the log.
- **Honesty of docs and comments: 3.** Careful about what is open, but three statements are false: "leaves nothing on the log", "goes on the log alone", and "only here".

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `pose.rs` and its rows.

- **The one that matters most: the stage's feet are a second read of `end_candidates`' feet.** `pose.rs:2287-2296` and `pose.rs:1207`. Q1. Same point, same span, same seed, a few calls apart. The caller holds the first answers. M1 is a symptom of it. *Sure.*
- **`one_curve` is read twice for a pair of one curve**, once off the log and once on it. `pose.rs:2327`, `pose.rs:2359`. Q7. The comment explains the double read at some length. *Sure* that it happens, *unsure* that it matters: I measured no slowdown over 500 pairs.
- **`some_apart_bound` takes a predicate so that a test can collect its bounds.** `pose.rs:2258`. Q7. The production caller always passes the same closure, and the rows pass one that always says no. An iterator would say so more plainly. *Likely.*
- **The terms of the charge are written three times**: `pose.rs:2273`, and twice in `spans_apart_rows.rs` (the fuzz's `size` and the pin's `terms`). Q1. The pin then checks the code against its own copy of the formula. *Sure.*
- **"The caller passes the normal of its own plane, a line with the other's" is held by a comment.** `pose.rs:2255`. Q2. The callers and the test helper each rebuild that pairing. *Likely.*
- **The `far-centre` reason is one stock sentence pasted at every site**, this one included, where it is untrue of a line. Q2. Look at the other sites of the class. *Likely.*
- **`first_road`'s docs were written for one reading and now serve several.** `pose.rs:2018-2024`. Q4. They speak of "a longer one that answers without it" and do not say that a caller must put the whole attempt inside. *Likely.*
- **`a_pair_whose_ends_met_is_not_read_apart` cannot fail on the guard that it is named for.** Q3. It asserts that the bounds are short, and stays green with the guard gone. The PR says as much. *Sure.*
- **The *Not yet* for the ellipse is written in four places**: the README, the module docs, `about`'s docs and the filed row. Q2. *Unsure.*

## What I executed, and what I did not

- **Ran:** the bounds search, the head and merge-base comparison (all 2,500 cases at 1e-6 and at 1e-9; the first 1,400 at 1e-12, less the two of N6), 16 mutants against geom-brep's `curve_pair` rows, `a_thin_far_ellipses_level_…` on both trees, a shared-end probe, `work.py lint` and the bare-rounding gate.
- **Not run:** topo, sweep and the other crates' suites, the rest of the slow set, the other gates, k-lint, clippy, any K but 10, and a parameter box driven over a document. I take the author's suite counts as reported.
- **At 1e-12 a few pairs built to meet read "no meeting" at the base and at the head alike**, with the stage silent. I did not find out whether they are wrong or are my own large carriers rounding apart.
- I first read `f5d63dee5c`. Nothing ran on it, and everything above was run or read again on the new head.
- **Lane isolation:** I opened no other review or analysis branch and no comment on the PR. I read the PR body.

The probes are `curve_pair/review_k7_probe.rs` and `review_k7_bounds.rs`. The mutants are `review/spans-apart-k7/mutants.patch`, switched by `K7_MUT`, with their results in `mutants.txt`.
