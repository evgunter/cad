---
id: a-pair-of-lines-that-one-line-answers-is-refused-where-the-other-comes-first
kind: issue
title: Whether two lines are answered or refused hangs on which edge comes first, where one line reads the pair and the other leaves it open
status: closed
opened: 2026-12-27
priority: P1
cost: M
branch: boxfinish/an-on-carrier-gap-over-a-box
refs: [two-lines-tilted-over-an-overlap-of-about-the-escalation-meet-over-a-box-where-a-member-runs]
closed: 2026-12-27
pr: 11827
---

An answer about two edges must not depend on which comes first. After PR 11827
the two orders never give two answers, but one can refuse where the other
answers, and the record they leave differs. Counted over 100,000 drawn pairs a
cell at ε 1e-9, about the band's edge:

| draw | what parts | before 11827, `f64` / box | after it, `f64` / box |
|---|---|---|---|
| slight tilt | pose answered against refused | 501 / 1,757 | 407 / 732 |
| | verdicts of a pose both answer | 6,695 / 7,678 | 5,599 / 5,094 |
| | meeting answered against refused | 139 / 1,063 | 35 / 218 |
| any angle | pose answered against refused, or two answers | 1 / 251 | 1 / 55 |
| | verdicts of a pose both answer | 3,632 / 3,785 | 3,579 / 3,698 |
| | meeting answered against refused | 1,161 / 1,787 | 1,161 / 1,589 |

**Where it comes from.** Three places in `crates/geom-brep/src/curve_pair` read
the pair from the first line alone:

- `beside` keeps the second line's reading only where the first has no overlap
  or the second runs;
- `route` reads the tilt's reach and the middle offset at the overlap's middle on
  the first line. At the edge of "level", one order reads level and refuses on
  the offset, and the other reads a crossing;
- the crossing is handed on as one point, on the first line, and both edges are
  asked with it. Two lines that pass 0.6 ε apart near an end meet, and the
  second's point there stands 1.07 ε from the first's end and refuses.

**The rule.** Each line is asked, a line that answers speaks for the pair, and
the pair is left open only where neither answers. And the crossing is the two
lines' closest pair, a point on each, each edge asked with its own.

What is left after it is a meeting's ring, for every kind of pair:
`a-meetings-ring-is-centred-on-the-first-edges-end-so-an-open-end-is-answered-for-in-one-order`.

## Closed (2026-12-27)

Each line is asked, in one place (`either` in `pose.rs`), and how the two lie is
one question with its answer alone on the record (`EdgePairPose::LinesLie`). The
crossing carries a point on each line. The rows are
`no_run_over_a_box_rows::either_order_gives_one_pose_and_one_record` and
`two_lines_that_pass_at_an_end_meet_there_in_either_order`.
