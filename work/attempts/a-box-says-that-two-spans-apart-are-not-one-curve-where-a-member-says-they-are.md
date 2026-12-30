---
id: a-box-says-that-two-spans-apart-are-not-one-curve-where-a-member-says-they-are
kind: issue
title: A box of two arcs that stand apart says that they are not one curve, where a member says that they are
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P2
---

Found by the review of PR 12178, and older than it. Two arcs with no meeting, whose
circles are one to within about the band, answer `Meetings::shared` as `Some` where
their carriers are read as one curve and as `None` where they are not. Over a box
that leaves that open the answer is `None`, nothing on the record says so, and a
member can answer `Some`.

**The two sites** (`crates/geom-brep/src/curve_pair/`), each of which drops an
undecided `EdgePairPose::OneCurve`:

- `pose.rs`, `conic_conic`, both exits where the spans are proved apart
  (`EdgePairPose::SpanClear`). That proof is of no meeting, and not of `shared`.
- `plane.rs`, `closed_or_parted`, where the carriers refuse and the spans are then
  shown apart.

**Failing poses.** Circles about one centre, of radii 1 and 1 + 1.1ε + p, p over
±0.2ε, at ε 1e-9 and 1e-6. At p = −0.2ε and −0.12ε a member answers `Some(Same)`.
The box and its middle answer `None`, with one record and nothing undecided:

| Pair | Runs |
|---|---|
| given in one plane | [0, 0.5] and [1, 1.5] |
| in space | the same |
| given in one plane, sharing a vertex | [0, 0.5] and [0.5, 1] |

The review drew 6,000 pairs about one curve at each ε (`attempts/review-pair-poses`,
`caf23f927ad`). Of the boxes that answer, these certify falsely, at 1e-9, 1e-6 and
1.37e-12: two circles in one plane, 32, 33 and 33 of about 2,480; in space, 5, 5 and
5 of 3,088 to 3,821. With ellipses it is about as many.

**Who reads it**: `loop_crossing.rs:394-400` and `curve_face.rs:795-810` branch on
`shared`. No body was looked for.

**Who has the cure**: the lane whose branch is `attempts/a-meeting-says-its-answer`
(`one_curve_left_open`, `whether_one_left_open`). Ask it before touching either site.

**Done when** each of the three poses is undecided over its box, or says what every
member does.

## Closed (2026-12-29)

Both sites leave the reading beside the answer where a member may read one curve
(`one_curve_left_open`, `whether_one_left_open`, `crates/geom-brep/src/curve_pair/pose.rs`).
The three poses are
`answer_rows::whether_two_arcs_about_one_centre_are_one_is_left_open_over_a_box`. In a draw
of 9,994 and 8,221 boxes about one curve in space, and of 7,403 in one plane, none holds a
member that answers otherwise.

**Two spirics are a third site** (`walk.rs`, `meet`), found by both reviews of PR 12220 and
cured with it: the walk answered and dropped what `one_spiric::one_curve` had left open. The
row is `answer_rows::whether_two_spirics_are_one_is_left_open_over_a_box`. Of a spiric against
itself moved, 4,003 boxes answer with nothing open over the three tolerances, and none holds a
member that answers otherwise. Undone, 24 of 3,738 did. Two splines are said to be one only
along a run that they share, which the walk finds or refuses: 944 such boxes, none of which
parts from its members.
