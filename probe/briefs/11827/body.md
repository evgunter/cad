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
- **The crossing of two lines is a point of one and its foot on the other**, so its two places are one place on two lines. Where that leaves something open over a box, the other line's point and its foot are read the same way, and an answer of either speaks for the pair. The two places and the gap are decided in the pair's order from either line, so the record does not say which it was. The place is on both lines within the zero. Along shallow lines the two orders may name places further apart than that: 65 of 60,000 drawn pairs at ε 1.37e-12 and 1 at 1e-9, as on main.
- **Two lines given in one plane are read so too.** A gap past the band there used to refuse as a contradiction of the plane, and is now no meeting. Nothing is lost by it: such a pair is held in the plane's own coordinates, where that gap is zero, so the refusal could never notice a false plane.

**No charge for the tilt.** A charge of `4·s·ε` on the length was the other way to make the two lengths agree. It closes fewer boxes. Boxes whose overlap is 2 to 13 ε at some member, and short of 10 ε at every member sampled, about 10,200 a row, and how many close (counted on an early commit of this branch):

| ends move by up to | both lengths | with the distance | with the charge | the charge alone |
|---|---|---|---|---|
| 1 ε | 7,010 | 8,992 | 5,682 | 1 |
| 0.1 ε | 9,914 | 10,111 | 7,263 | 1 |
| 0.01 ε | 10,288 | 10,295 | 7,531 | 0 |

## Answers that move

Measured against main `7db57b43af5`, at `11e15a674db` with that main merged. The branch now holds main `b546a8ec11c`. The draws crowd the band's edges, so the shares say nothing about ordinary models.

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

**The crossing, by exact arithmetic.** An oracle outside the crate judged 60,000 pairs at each of three ε, half of them at very shallow angles, in both orders, main against here:

| | main | here |
|---|---|---|
| a crossing whose two places stand over 1.01 ε apart | 0 | 0 |
| a crossing inside both edges, of edges that are past the zero of each other | 0 | 0 |
| one order refuses where the other answers | 112 | 0 |
| both answer and name different meetings | 0 | 0 |
| an answer of main's lost or changed | | 0 |

- **A meeting at an end can stand past ε, by the end's own rule** (C5: an end owns what is joined to it). A crossing whose place is within the zero past an end is that end's, and the end is then off the other edge by the zero along and the zero across. 54 of these are answered here where main refused in that order, the farthest at 1.29 ε. The farthest of all, two ends 1.54 ε apart, main answers too. In the review's own larger draws it was 1.73 ε, again two ends.
- In 90,000 pairs of other draws, two pairs at 1.37e-12 are named at another end in each order, alike on main: they overlap by 10.05 ε, at the escalation. Filed as `an-overlap-at-the-escalation-is-named-at-another-end-in-each-order` (P3).

## The records of a box and its members

A caller that logs a leaf and its witness refuses a leaf whose record differs, and never splits it. Closed boxes against nine members each, in the hunt, where the record differs though the answer does not:

| first difference | `Interval`, main → here | `Sym<Interval>`, main → here |
|---|---|---|
| a run, both | 18 → 0 | 0 → 0 |
| no run: the overlap, the level or the end's order, or one record ends first | 3,275 → 0 | 2,226 → 0 |
| no run: `LinesLie`, a member one line and the box neither | 0 → 596 | 0 → 286 |
| no run: `LinesLie`, the box one line and a member neither | 0 → 0 | 0 → 6 |
| no run: `MeetRead::Same` on the member's record alone | 0 → 0 | 10 → 20 |

These counts, and the shares above that name no version, are of this PR at `11e15a674db`, before the crossing was changed. That change moves no reading of a run. The crossing table is of `7d719984653`.

- **The 596 and 286** are two lines end to end over a box, some members one line and some not. Filed with its least pair as `a-box-of-two-lines-end-to-end-records-neither-where-a-member-is-one-line` (P2).
- **The 6** are the same six readings where main's meetings differ. They are one drawn pair with an edge of 6e-9 m, 20 m out, and it is the members' own rounding: in exact arithmetic the three stand 0.72, 0.78 and 0.74 ε off, one line as the box says, and at the corner as `f64` stores it 1.34, 1.60 and 1.14 ε.
- **The one kind above main's is the last**: the same two drawn pairs as main's, now answered in both orders, where main refuses one. It is added to `a-decided-meeting-passes-an-open-same…` (P2).

**A box can answer a crossing where a member is refused**, by `route`, which is main's and untouched. In the first draw, at one member a reading: main 2,511, here 1,440. Filed with its least pair as `a-crossing-that-a-box-answers-is-refused-at-its-member-between-level-and-tilted` (P3).

## What a reviewer is asked to break

- **The new question as a claim:** that `LinesLie` says the same of a box and of each member that answers, and the same in both orders.
- **`either`'s reasons** why what the other line left open may go unsaid, answer by answer.
- **That a pair which decides hides no member's other answer.** What the meetings pass over (`MeetRead::Same`) rests on three arguments that no row holds, filed as `a-decided-meeting-passes-an-open-same-by-arguments-that-no-row-holds`. The draws compare whether there is a run and, in the hunt, which ends the meetings are at.
- **The tilt's no**, at its edge: K near 2, and overlaps just past the escalation.
- **The crossing's one place**: that a point past an end of either edge is no meeting of its own, and that an answer from either line speaks for both.

## Mutants

Each over the 93 rows of two lines, on `11e15a674db`, before the crossing was changed; 93 pass with no fault.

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
| one whole line refuses on an offset that its box leaves open | 1 |

The crossing and the run left open, over the rows of `no_run_over_a_box_rows`. The first five ran on `7d719984653`, the last on `dbc66e7f8f7`. The swapped sides can no longer be written: the code they broke went with the last change.

| fault | rows red |
|---|---|
| the second line's own point again, and not the foot | 1, on each of its two pairs |
| the crossing read from the first line alone | 1 |
| the second reading's answer at the first's point | 1 |
| the second reading's two sides swapped | 1 |
| a run left open asked of a pair only once a line answers | 1 |
| the second reading recorded with the two edges the other way round | 1 |

## Reviews

One reviewer, three times. What moved the code:

1. **The whole PR:** near K 2 a box could still say "no run" over a member that runs, and a pose's record hung on which readings gave it. So "no run" became a question of its own and how two lines lie became one answer on the record.
2. **The rewrite, at `9955a9d780e`:** each line's own crossing point rounds by itself, so on shallow lines the two parted, and two edges 7.05 ε apart read as meeting. So the crossing is one point and its foot. No row held a run left open being told ahead of a final refusal; one does now.
3. **That fix, at `7d719984653`:** no false answer. A crossing read from the second line recorded the two edges the other way round, so a box that needed it parted from its members for good. It now records in the pair's order.

## Checks

On `dbc66e7f8f7`:

- `curve_pair` whole, with its slow rows: 763 of 764 pass. The one that fails is main's too, `arc_held_rows::two_arc_held_ellipses_through_one_point_meet`. The build also held the review's hunts and a switch that restores the old record order, off here.
- The new row on the record's order passes at three ε in both orders, and is red with the old order.
- The review's hunts with and without that change: @@HUNTS@@
- The PR's gate and closure job: @@GATE@@

On `1cfb4f4e93e`, whose code differs by the record's order alone: a hosted run of `tongue_rows::{at_f64,at_interval}::rows::a_far_corner_back_within_the_band_is_refused_and_one_past_it_is_embedded`, the two that had not finished here in a debug build. Both pass, in 845 and 862 seconds.

On `9955a9d780e` or its code at `11e15a674db`, main `7db57b43af5` merged, **before the crossing was changed, and not repeated by hand**:

- `geom-brep`, `topo` and `sweep` at the ci profile: 15,205 of 15,205 pass. `topo`'s census with its slow rows: 640 of 640.
- **Corpus documents**, each variable moved alone by ± 1e-3 over one leaf, cut off at 150 seconds a document: 462 variables were reached on both sides, 243 certify on each, and every answer and reason is the same. 17 of 38 documents were cut off on main and 16 here, so their later variables are not compared. `corpus_finish_count` passes on both.

- The doc gate was red there on `font-reader`'s ambiguous `line` link alone, which was main's (`the-doc-gate-rejects-the-font-readers-ambiguous-line-link`).

**Filed:** the three rows named above, `a-decided-meeting-passes-an-open-same-by-arguments-that-no-row-holds` (P2), `a-meetings-ring-is-centred-on-the-first-edges-end-so-an-open-end-is-answered-for-in-one-order` (P2) and `a-meeting-that-refuses-after-placing-a-point-reads-as-no-run` (P3).

**Closed:**
- `two-lines-tilted-over-an-overlap-of-about-the-escalation-meet-over-a-box-where-a-member-runs`
- `a-meeting-over-a-box-decides-no-run-where-a-member-shares-one`
- `a-pair-of-lines-that-one-line-answers-is-refused-where-the-other-comes-first`
- `one-short-line-is-refused-for-good-on-its-direction-where-a-member-runs`
- `two-lines-meeting-beside-an-end-answer-in-one-order-and-refuse-in-the-other`
- main's red row `main-red-a-shared-runs-members-disagree-with-the-box`: `two_boundaries_that_share_a_run_record_what_every_member_records` fails on main `d5627c47558` and passes here.

---
_Generated by [Claude Code](https://claude.ai/code)_
