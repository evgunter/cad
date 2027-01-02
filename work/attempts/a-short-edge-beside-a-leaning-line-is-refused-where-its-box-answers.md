---
id: a-short-edge-beside-a-leaning-line-is-refused-where-its-box-answers
kind: issue
title: Two lines, one of them short, are refused at a member of a box that answers, whether or not they meet
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by the draw of boxes against their members on
`attempts/a-meeting-says-its-answer` (2026-12-29). Main answers the same.

A segment 8e-9 m long passes a longer line about 1e-8 m off, leaning on it. A box
about the pair says that they do not meet, with nothing left open, and members of it
refuse. **The box is right**: by their coordinates the two stand just past the escalation
of each other in all three.

Of 37,347 boxes of two lines that answer so (ε 1e-9, one quantity boxed, drawn beside
a turn), 3 hold such a member. In two the middle refuses too, so the leaf's witness
does not build and nothing is certified. In the third the middle answers and one edge
refuses, so a leaf could certify over a value that does not build.

| | first line: its height `off` at `x = 0`, lift, turn, slant | its span | the second, along `x` | boxed | a member's refusal |
|---|---|---|---|---|---|
| 1 | 6.829700180274328e-10, 1.1257238671475823e-8, -0.08042320705682204, 0 | -0.4709181039611779 to 0.662948550346703 | 0 to 7.840833202602077e-9 | its start, ± 2.668112052288055e-9 | `Unsettled::Meter` of `EdgePairPose::Offset`, the middle too |
| 2 | 1.0128847363480426e-8, 0, 0.004909004955799575, -1.1518681158448976 | 0 to 1.159433549086612e-9 | -9.982172194479296e-10 to 8.204780533701692e-9, given first | the first's start, ± 7.273515975469352e-10 | `EdgePairPose::Tilt` in the gap, the middle too |
| 3 | -1.0784576709010345e-8, 0, 0.03071091392051084, 0 | 8.556451085400336e-10 to 0.3063040463643852 | -2.3907549981067755e-8 to 1.355907758488353e-8 | the first's start, ± 9.706453828593463e-10 | `Unsettled::Meter` of `EdgePairPose::Offset`, at the lower edge alone |

**No body shows one yet, so it is P2.** A leaf about such a pose whose middle answers could
certify over a value that does not build. A body that does it makes this row P1.

## Wider than the three (2026-12-30, a review of PR 12220)

A draw of 139,501 boxes of two lines that answer with nothing open found 9 more, 2 of
63,111 at ε 1e-9 and 7 of 76,390 at 1e-6.

- **In 6 of the 9 the lines meet**, and the box says so, 4 of them with a place taken in.
- **The short line is longer**: about 130 to 1,760 zeros, and up to 2,260 in shorter draws.
- **The members refuse** on `EdgePairPose::Offset` in the band, at 1.0 to 1.7 zeros where the
  two meet. In 2 of the 9 the refusal is an `Unsettled::Meter`.
- **In 7 an end is stated off its carrier** by under a zero, as a body's edge may be.
- **The middle can answer.** In two of those at 1e-6 the box, its lower edge and its middle
  say the same, and the upper edge refuses.

One, at ε 1e-9, main alike, whose box and lower edge answer and whose middle and upper
edge refuse:

| | |
|---|---|
| first line | along x, from -3.436e-6 to 0.20284 |
| second line | from (-2.5237e-9, 6.8078e-10, 0), yaw -1.05992e-6, stop 1.2160e-8 |
| its start vertex | (3.03e-10, 4.34e-10, -7.21e-10) off its carrier |
| boxed | its start, -9.451818139586701e-4 to -9.451813619710721e-4 |

## Where it comes from

Traced to `line_line` (`crates/geom-brep/src/curve_pair/pose.rs`): the screens and
`EdgePairPose::EndToEnd` read alike in both, and `Laid::lie` answers over the box and
not at the member. By reading, for the first and the third: `route` asks whether the
tilt is level over the nearer span. A member that is level there, with an offset past
the band, refuses (`Unsettled::Meter`). A box that is not shown level goes on to the
farther span's reach, by which the two cross, and answers. The second was not traced
further.

## Cures to try

A level pair whose offset is past the band and whose tilt crosses over the farther
span has an answer: the crossing, which is then read on both spans. The member would
give it as the box does. Or `route` leaves its undecided level reading beside a
crossing, which costs boxes and keeps the refusal.

**Closes when** the three poses and the review's are rows that hold the box to its members.
