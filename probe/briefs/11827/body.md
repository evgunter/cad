Two edges on nearly one line either share a stretch of it (a *run*) or do not, and a census, a union and a cut each act on the answer. A box of parameter values could be told "no run" where one of its members has one, and the answer could turn on which edge was named first. Now a box's answer on a run is every member's, and the two orders never give two answers, though one can still refuse where the other answers.

## What was wrong

Whether two edges share a run is asked of their lines' pose. Two faults, on main:

1. **A box could say "no run" where a member runs.** An overlap or an offset that the box left open was dropped once the tilt answered a crossing. `topo` drops the log of a pair that decides (ledger row F54), so nobody heard.
2. **The answer hung on which edge came first.** The overlap and the offsets were read along the first line alone. Of two tilted lines, one length can be short of the escalation and the other past it.

## What changes

- **Each line is asked how the pair stands, and a line that answers speaks for it** (`either`). Where both answer and differ, a fixed order picks one: a run, then one line, then apart, then the rest. Where neither answers, the pair is refused, for good only where both lines are. So the order of the two edges picks no answer. At `f64` the pose is now refused in both orders or in neither.
- **How two lines lie is one question on the record**, `EdgePairPose::LinesLie`: a run, one line, or neither, with the sense beside the first two. The readings behind it no longer stand on the record by themselves, so a box and a member that answer alike by different readings record the same.
- **"No run" is asked by itself** (`Laid::run_left_open`), before any answer that says so, and ahead of a refusal too. No member runs where along each line one of three conditions holds of none (the overlap, the offset at either end), or where the tilt keeps them all from it: the farther end of the overlap is off by at least half of what the lines part over it, and a run's overlap is longer than the escalation's width. `topo`'s own call beside the pose goes.
- **An overlap is no longer than the distance between the two ends that bound it.** Two edges off one stored vertex have that distance zero, however far their other ends move.
- **One line whose overlap is past the band is a run**, by whichever road it was found.
- **The crossing of two lines is their closest pair, a point on each**, and each edge is asked with its own point. The gap between them is a point's distance from the other line, read from either.

**No charge for the tilt.** A charge of `4·s·ε` on the length was the other way to make the two lengths agree. It closes fewer boxes. Boxes whose overlap is 2 to 13 ε at some member, and short of 10 ε at every member sampled, about 10,200 a row, and how many close (counted on an early commit of this branch):

| ends move by up to | both lengths | with the distance | with the charge | the charge alone |
|---|---|---|---|---|
| 1 ε | 7,010 | 8,992 | 5,682 | 1 |
| 0.1 ε | 9,914 | 10,111 | 7,263 | 1 |
| 0.01 ε | 10,288 | 10,295 | 7,531 | 0 |

## Answers that move

Measured against main `7db57b43af5`, which is merged here. The draws crowd the band's edges, so the shares say nothing about ordinary models.

**`f64`: nothing that main answers is newly refused**, in any draw below. Two edges off one vertex, crossing or passing, at angles of 1e-10 to 1 and 1 mm to 100 m long, answer the same to the byte: 400,000 readings at each of ε 1e-9 and 1.37e-12. The others:

| `f64` readings | ε | refused → a run | refused → meetings | meetings → a run |
|---|---|---|---|---|
| lines about 10 ε apart in length, or at any angle, 200,000 pairs in both orders | 1e-9 and 1.37e-12 | 97 | 1,715 | 47 |
| edges nearly on one line, 200,000 | 1e-9 | 2 | 146 | 1 |
| the same | 1e-6 | 2 | 134 | 1 |
| the same | 1.37e-12 | 11 | 136 | 31 |
| overlaps of 8 to 12 ε at a tilt, 360,000 | 1e-9 | 1,390 | 14,236 | 278 |
| the same | 1.37e-12 | 1,376 | 14,364 | 357 |
| long overlaps at a tilt, 360,000 | 1e-9 | 0 | 0 | 0 |
| the same | 1.37e-12 | 106 | 0 | 0 |

**False answers, main → here.** A box against its members, and one order against the other, on whether there is a run:

| draw | box against member | order against order |
|---|---|---|
| overlaps of 8 to 12 ε at a tilt, 1e-9 | 210 → 0 | 278 → 0 |
| the same, 1.37e-12 | 194 → 0 | 357 → 0 |
| edges nearly on one line, 408,000 readings over `Interval` and `Sym<Interval>`, three ε | 160 → 0 | not counted |
| the review's hunt, two seeds, six settings of ε and K | 498 → 0 | 599 → 0 |

**One order refuses where the other answers**, in the hunt: 5,911 → 1,119 at `f64`, 341 → 59 at `Interval`, 514 → 108 at `Sym<Interval>`. In the first draw of the table above, `f64` meetings: 1,299 → 41, all after a pose that both orders answer. The rest hang on which found meeting a point is compared with (`a-meetings-ring-is-centred-on-the-first-edges-end…`).

**What a box pays.** Boxes that main answers and that are refused here:

- edges nearly on one line: 73 of 408,000;
- overlaps of 8 to 12 ε: 7 and 13 of 40,000;
- the first draw, which is drawn where a run is in question: 1,335 of 400,000, of which 1,178 on the overlap or an offset that some member may run by. 4,945 go the other way.

**Final refusals.** A final refusal is never split, so one over a box with members that answer loses them. In 96,000 box readings of the hunt, 721 that main refused for good are answered here. 24 where some member answers are newly final. In 14 of those main answered "no run" in one order and refused for good in the other; the other 10 main refused, open. 27 more are newly final where none of the nine members sampled answers.

## The records of a box and its members

A caller that logs a leaf and its witness refuses a leaf whose record differs, and never splits it. Closed boxes against nine members each, in the hunt, where the record differs though the answer does not:

| first difference | `Interval`, main → here | `Sym<Interval>`, main → here |
|---|---|---|
| a run, both | 18 → 0 | 0 → 0 |
| no run: the overlap, the level or the end's order, or one record ends first | 3,275 → 0 | 2,226 → 0 |
| no run: `LinesLie`, a member one line and the box neither | 0 → 596 | 0 → 286 |
| no run: `LinesLie`, the box one line and a member neither | 0 → 0 | 0 → 6 |
| no run: `MeetRead::Same` on the member's record alone | 0 → 0 | 10 → 20 |

- **The 596 and 286** are two lines end to end over a box, some members one line and some not. Filed with its least pair as `a-box-of-two-lines-end-to-end-records-neither-where-a-member-is-one-line` (P2).
- **The 6** are the same six readings where main's meetings differ. They are one drawn pair with an edge of 6e-9 m, 20 m out, and it is the members' own rounding: in exact arithmetic the three stand 0.72, 0.78 and 0.74 ε off, one line as the box says, and at the corner as `f64` stores it 1.34, 1.60 and 1.14 ε.
- **The one kind above main's is the last**: the same two drawn pairs as main's, now answered in both orders, where main refuses one. It is added to `a-decided-meeting-passes-an-open-same…` (P2).

**A box can answer a crossing where a member is refused**, by `route`, which is main's and untouched. In the first draw, at one member a reading: main 2,511, here 1,440. Filed with its least pair as `a-crossing-that-a-box-answers-is-refused-at-its-member-between-level-and-tilted` (P3).

## What a reviewer is asked to break

- **The new question as a claim:** that `LinesLie` says the same of a box and of each member that answers, and the same in both orders.
- **`either`'s reasons** why what the other line left open may go unsaid, answer by answer.
- **That a pair which decides hides no member's other answer.** What the meetings pass over (`MeetRead::Same`) rests on three arguments that no row holds, filed as `a-decided-meeting-passes-an-open-same-by-arguments-that-no-row-holds`. The draws compare whether there is a run and, in the hunt, which ends the meetings are at.
- **The tilt's no**, at its edge: K near 2, and overlaps just past the escalation.
- **The crossing's two points**: that a pair past an end of either edge is no meeting of its own.

## Mutants

Each over the 93 rows of two lines, on the merged code; 93 pass with no fault.

| fault | rows red |
|---|---|
| the pair is read along the first line alone | 7 |
| the first line that answers speaks, whatever the other says | 6 |
| whether a member runs is never asked | 4 |
| the tilt's no ten times too strong | 4 |
| "no run" is asked along the first line alone | 3 |
| the tilt's no left out | 3 |
| the wrong two ends across | 2 |
| both ends have to be off the line | 2 |
| it is not asked of a pair that parts inside its overlap | 1 |
| one line past the band stays one line | 1 |
| a final refusal is preferred to one that a split may answer | 1 |
| no distance between ends | 1 |
| only the two spans' own lengths, no distance across | 1 |
| the direction read along the first line always | 1 |
| a crossing asked of both edges at the first's point | 1 |
| the gap read from the first's point alone | 1 |
| one whole line refuses on an offset that its box leaves open | 1 |

## Checks

On `9955a9d780e` or its code at `11e15a674db`, main `7db57b43af5` merged (what lies between is a doc link and tracker rows):

- `geom-brep`, `topo` and `sweep` at the ci profile: 15,205 of 15,205 pass.
- `topo`'s census with its slow rows: 640 of 640. `curve_pair` with its slow rows: 734 of 735. The one that fails is main's too, `arc_held_rows::two_arc_held_ellipses_through_one_point_meet`.
- Every target of the workspace compiles. Clippy on `geom-brep` and `topo`, formatting, every gate script and `work.py lint` pass.
- The doc gate is red on `font-reader`'s ambiguous `line` link alone, which is main's (`the-doc-gate-rejects-the-font-readers-ambiguous-line-link`).
- Before main was merged, the whole library sets of `geom-brep` and `topo` with the slow rows: 10 failures, each of which fails on main too.
- **Two tests gave no result**: `tongue_rows::{at_f64,at_interval}::rows::a_far_corner_back_within_the_band_is_refused_and_one_past_it_is_embedded` had not finished after 26 minutes when they were stopped. They are running again.
- **Corpus documents, on the first version of this PR and not yet on this one**: each variable moved alone by ± 1e-3 over one leaf, 450 variables were reached on both sides and 188 certify on each, the same ones, with the same reasons for every refusal. 18 of the larger documents were cut off at 150 seconds. The repeat on this head is running.
- Not run: any other crate's suite here, a wider box or a larger leaf budget on the corpus.

**Filed:** the two rows with least pairs above, `a-decided-meeting-passes-an-open-same-by-arguments-that-no-row-holds` (P2), `a-meetings-ring-is-centred-on-the-first-edges-end-so-an-open-end-is-answered-for-in-one-order` (P2) and `a-meeting-that-refuses-after-placing-a-point-reads-as-no-run` (P3).

**Closed:**
- `two-lines-tilted-over-an-overlap-of-about-the-escalation-meet-over-a-box-where-a-member-runs`
- `a-meeting-over-a-box-decides-no-run-where-a-member-shares-one`
- `a-pair-of-lines-that-one-line-answers-is-refused-where-the-other-comes-first`
- `one-short-line-is-refused-for-good-on-its-direction-where-a-member-runs`
- `two-lines-meeting-beside-an-end-answer-in-one-order-and-refuse-in-the-other`
- main's red row `main-red-a-shared-runs-members-disagree-with-the-box`: `two_boundaries_that_share_a_run_record_what_every_member_records` fails on main `d5627c47558` and passes here.

---
_Generated by [Claude Code](https://claude.ai/code)_
