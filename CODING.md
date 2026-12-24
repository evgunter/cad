# Blind coding: PR 10373 at 0151a58394

Inputs: `A.md`, `B.md`, protocol items 6 and 7, and the code at the commit (read only; nothing was executed by the coder).
"Demo" = the reviewer reports an execution result; "insp" = by reading. "claim" as a severity = mentioned unrated in the claims section. MINORs that bundle several surviving mutants are split, one finding per unpinned behaviour.

## 1. Findings

| # | Finding | A | B | Coding | Class | A how | B how | Severity divergence |
|---|---|---|---|---|---|---|---|---|
| 1 | `Beside::Ends` offers no candidate on a false premise: a true skew end meeting is refused at K = 10 and silently missed at low K. Includes the false comment and docs, the undisclosed answer-to-refusal change, and B's surviving mutant "crossing offered at `Ends`" | MAJOR | MAJOR | BILATERAL | code | demo | demo | none |
| 2 | Seeded row `every_reading_of_two_lines_holds_of_the_segments` fails on its population floor in about 1 run in 18 at default effort (17 of 300) | MAJOR | - | UNILATERAL-A | test-gap (defective test) | demo | - | n/a |
| 3 | Public `curve_pair::pose` passes no ends, so an end meeting now poses as `Generic([])`; the comment "read before the pose" is unenforced there | MINOR | - | UNILATERAL-A | contract-API | insp | - | n/a |
| 4 | `beside` drops its record when the pair then refuses by the reading held in it: a refusal on no log. Includes the `OpenDistance` style point, made by both | MINOR | MINOR | BILATERAL | code | demo | demo | none |
| 5 | `parallel_margin_rows`: between the two thresholds, where the drift exceeds E, `held_off` may not certify; the row skips that range and no doc says so | MINOR | NOTE | BILATERAL | test-gap / doc | demo | insp | one step |
| 6 | Unpinned: the run's witness at the middle, not at an overlap end | MINOR | MINOR | BILATERAL | test-gap | demo | demo | none |
| 7 | Unpinned: `Coincident` where projections meet end to end | MINOR | MINOR | BILATERAL | test-gap | demo | demo | none |
| 8 | Unpinned: the gap offset's held reason | MINOR | MINOR | BILATERAL | test-gap | demo | demo | none |
| 9 | Unpinned: the lever of the run's sense | MINOR | - | UNILATERAL-A | test-gap | demo | - | n/a |
| 10 | Unpinned: the `Route::Level` whole-span test and `Unsettled::Meter` for two lines | MINOR | - | UNILATERAL-A | test-gap | demo | - | n/a |
| 11 | Unpinned: the overlap's rounding charge | - | MINOR | UNILATERAL-B | test-gap | - | demo | n/a |
| 12 | Unpinned: the run's margin joined from both ends | - | MINOR | UNILATERAL-B | test-gap | - | demo | n/a |
| 13 | Unpinned: the splice of `beside`'s record where it answers | - | MINOR | UNILATERAL-B | test-gap | - | demo | n/a |
| 14 | At low K a definite run contradicts another definite answer across operand orders (B adds: the run can be a steep crossing, and the "cosine near one" comment is false) | claim (6) | MINOR | BILATERAL | code | demo | demo | A unrated |
| 15 | Stale doc on `finish` ("takes about twice that"), `curve_pair.rs:1111-1118` | Style | MINOR | BILATERAL | doc | insp | insp | Style against MINOR |
| 16 | Other docs still resting on "one curve over both spans" (`curve_face.rs`, `census.rs`, `reduce.rs`, others) | Style | - | UNILATERAL-A | doc | insp | - | n/a |
| 17 | `screened`'s pad regrouped, so the line and conic margin is not bit-identical | NOTE | claim (10) | BILATERAL | code | demo | insp | B unrated |
| 18 | The run's `Hit::On` margin is the lo end's reading and can understate the middle's | NOTE | - | UNILATERAL-A | contract-API | insp | - | n/a |
| 19 | `beside`'s offsets are anchored at named starts, up to 2ε off for joined spans | NOTE | - | UNILATERAL-A | code | insp | - | n/a |
| 20 | `stretch_reading.rs` rests on a meeting that the pass does not report along a run | NOTE | - | UNILATERAL-A | code | insp | - | n/a |
| 21 | Pre-existing: an end meeting accepted a little past ε | NOTE | claim (1) | BILATERAL | code | demo | demo | B unrated |
| 22 | The census's own line reader and the table now differ on a short partial overlap | NOTE | - | UNILATERAL-A | code | insp | - | n/a |
| 23 | The PR's reader table is incomplete (different omissions named; see section 4) | claim (7) | claim (7) | BILATERAL | claim | insp | insp | none |
| 24 | A 9.9z span is a definite end meeting and a 10.02z one a definite run, with no refusal between | - | NOTE | UNILATERAL-B | doc | - | demo | n/a |
| 25 | The hosted "gate ok" is green with every other job skipped | - | NOTE | UNILATERAL-B | claim | - | insp | n/a |
| 26 | The seeded row's generator does not reach the skew end (T junction) case; B adds that it runs at K = 10 only | NOTE | Style | BILATERAL | test-gap | insp | insp | NOTE against Style |
| 27 | One question about two lines is read by several separate functions | Style | Style | BILATERAL | structure | insp | insp | none |
| 28 | `Pose::Run` and `Pose::Coincident` blur, and merge into one `Meetings::shared` | Style | Style | BILATERAL | structure | insp | insp | none |
| 29 | Dead `Route::Apart` and `Parallel` arms after the split; `Route` is too wide | Style | Style | BILATERAL | structure | insp | insp | none |
| 30 | `is_whole` drops a "no" at unknown cost to the log | Style | - | UNILATERAL-A | code | insp | - | n/a |
| 31 | The seeded row holds `Inside` and `Ends` only to `apart ≤ ε`, so a misplaced meeting passes | Style | - | UNILATERAL-A | test-gap | insp | - | n/a |
| 32 | Match arm order in `line_line` carries the policy | Style | - | UNILATERAL-A | structure | insp | - | n/a |
| 33 | The "79 build, 70 undecided" measurement has no row and no committed probe | Style | - | UNILATERAL-A | claim | insp | - | n/a |
| 34 | The module header's "Two lines" section: a decision procedure in nested prose (weak match; both unsure) | Style | Style | BILATERAL | doc | insp | insp | none |
| 35 | "Inside both spans by half a length that was decided" is itself in the gap | - | Style | UNILATERAL-B | doc | - | insp | n/a |

Coding judgement calls:
- **2 against 26.** B criticises the same row, but for what it covers. B never mentions its floor, its failure rate or its random seed, so 2 is unilateral.
- **12 against 18.** Both concern the run's margin. 12 is a missing row for the join, 18 is what the reported value means. Merging them would make one bilateral of two unilaterals; the tally is unaffected.
- **5.** The two describe the same range from different sides. Splitting it would not affect the tally.
- Not coded as findings: open points neither reviewer calls a defect (A on `1/s²` at a wide `Interval`; B on conditioning of its proposed cure; the 70 bodies the census leaves undecided).

## 2. Tally

| # | (a) unilateral MAJOR | (b) class | (c) dedup | (d) demonstrated | (e) fair pair | Enters |
|---|---|---|---|---|---|---|
| 2 | yes, A | yes, test-gap (it is equally a defect in test code) | one finding; A's Q3 floor point folds in | yes: 17 red runs of 300 | nothing in either report shows an interruption or truncation | **YES, for A** |

For 2, the code agrees with the mechanism: 30 draws at each of two ε, four readings a draw, the assertion `runs * 20 > read`, and a seed taken through `fuzz::start`. A's quoted "12 of 240" does fail that assertion. The rate is A's measurement and was not re-run.

Criterion (e) is judged from the reports alone; whether the pair meets item 4 is for the orchestrator to confirm.

Near misses:
- **1**: fails (a). Both raised it, both as MAJOR.
- **3, 9, 10** (A) and **11, 12, 13** (B): fail (a), raised as MINOR. 3 also fails (d).
- **4, 5, 6, 7, 8, 14**: fail (a), bilateral and not MAJOR.
- All others fail (a) on severity. 15, 16, 23, 24, 25, 33, 34 and 35 also fail (b), being doc or claim only, and 27, 28, 29 and 32 fail (b) as structure.

## 3. Counts

| | MAJOR | MINOR | NOTE | Style | Total |
|---|---|---|---|---|---|
| Unilateral A | 1 | 3 | 4 | 5 | 13 |
| Unilateral B | 0 | 3 | 2 | 1 | 6 |

Bilateral: 16 (1, 4, 5, 6, 7, 8, 14, 15, 17, 21, 23, 26, 27, 28, 29, 34). Total: 35.
If all surviving mutants are counted as one "unpinned behaviour" finding, 6 to 13 become one bilateral MINOR: bilateral 14, unilateral A 11 (1 MINOR), unilateral B 3 (0 MINOR), total 28.

**Tally: A 1, B 0.**

## 4. Contradictions between the reports

1. **Whether the loss of a type-level way to ask for "one curve over both whole spans" was disclosed.** A lists it under "Not disclosed"; B lists it under "Disclosed". This turns on the PR body, which the coder did not read. Unresolved.
2. **What the reader table omits.** A names five readers (`shared_edge_run`, `shared_interior_witness`, `interior`, `lying_on`, `spline_face`) and says two are reachable for two lines. B says there is "one omission", `boundary_meets_circle_only_at`, which A does not name. All six functions exist at the commit. The lists are disjoint, so B's count of one and A's list cannot both be complete.
3. **How many arms `line_line`'s final match has.** A says eight, B "a five-armed match". The match over `(routed, undecided)` has eight; B may mean another match.
4. **How far a lost meeting can lie along the line from the end** (finding 1). A says up to ε, B up to 2z. Both give √2 times the zero for the end's distance from the other span, and agree on the defect. Not resolved.

Differences that are not contradictions:
- **Bodies.** A saw no shape newly build; B saw 4. The operand sets differ.
- **Mutants.** A had 5 survivors of 19, B 7 of 19. The mutant sets and rows differ. A's "`Ends` to the tilt" was killed and B's "crossing offered at `Ends`" survived; those are different mutations.
- **Changed expectations.** B says they follow from the rule; A calls one premise in `parallel_margin_rows` fitted. B's NOTE 2 concedes the range that A means.
- **Verdict.** A NOT-MERGEABLE-AS-IS, B APPROVE-WITH-FIXES. Both hold finding 1 as blocking.
