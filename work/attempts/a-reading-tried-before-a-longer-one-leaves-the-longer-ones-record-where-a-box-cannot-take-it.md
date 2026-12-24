---
id: a-reading-tried-before-a-longer-one-leaves-the-longer-ones-record-where-a-box-cannot-take-it
kind: issue
title: A reading tried before a longer one leaves the longer one's record where a box cannot take it: two spans proved apart, two lines held off, and three more
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Cut from
`a-pose-that-asks-whether-the-found-meetings-are-all-leaves-which-road-answered-on-the-record`
(2026-12-24, found-roads lane), which turned the readings of what the ends
found into two questions of the reader door. These are the others that keep
`geom-brep` `curve_pair/pose.rs` `first_road`, or its door
`apart_from_the_log`: a shorter reading whose record is kept where it answers
and dropped whole where it does not, an undecided one included. A box that
cannot take it leaves the longer reading's record, its member the shorter's,
and the leaf is `Parted`.

- **Whether two spans are proved apart** (`spans_apart`,
  `EdgePairPose::SpanClear`): several lower bounds on their distance, the
  first past the band leaving its record. **The one that is seen**: 3 of
  40,000 boxes of the review's draw of PR 10287 still part, all on this. It is
  asked before every other reading of the pair, so a member that it answers
  skips them all. Some of its bounds never hold over a box (a closed span's
  chord), so a question left open wherever a bound is would hold a leaf open
  at every width. That has to be told apart first.
- **Whether two conics are one curve** (`conic_conic`), read before that
  stage, its record put back where the arms in one plane take it; and in it
  (`one_curve`) a gap proven zero, tried before the gap with its rounding
  charged.
- **Two lines held off along their overlap** (`held_off`).
- **Two end-to-end lines read whole** (`is_whole`) **or crossing**
  (`crosses`, `EdgePairPose::Tilt`).
- **A joined end off its carrier's own** (`curve_pair/plane.rs`
  `InPlane::span`, `MeetRead::EndOff`): it refuses where it answers.

Acceptance: `found_meeting_rows::a_box_that_answers_leaves_its_middles_record`
drops its exception for `SpanClear` and holds, and `first_road` has no caller
or each that is left says why no box parts there.
