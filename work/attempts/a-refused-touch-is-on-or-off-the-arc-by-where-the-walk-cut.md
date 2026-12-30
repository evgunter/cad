---
id: a-refused-touch-is-on-or-off-the-arc-by-where-the-walk-cut
kind: issue
title: Two conics' refused touch beside an arc's end is on the arc or off it by where the walk cut, so a box answers no meeting where a member refuses
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by the member check of PR 10980 (2026-12-26). Main at `33399621d0` and
`attempts/a-meeting-says-its-answer` answer the same pose the same way.

## What is so

Two conics nearly in one plane come within the band's gap of each other, just past
the end of an arc. The walk refuses the piece about that touch.
`certified_subdivision_touching` (`crates/geom-brep/src/half_angle.rs`) then asks
whether the piece lies off the arc (`HalfAngleRead::RefusedOffArc`): off it, the
pair answers, and else it refuses.

Where the piece ends is where the walk could cut, and a box and its member can
cut at different shares. In the pose below the box's piece ends short of the
arc, and a member's runs over its end. So the box answers "no meeting" with
nothing left open, and the member refuses with a `Touch`.

**The box is right**: past the piece the curves are decided apart, at every
member. It is the member that refuses for nothing. But `curve_pair`'s module docs
("What the record holds") ask that every member of such a box answers.

**The count** (2026-12-29, pairs drawn beside a turn of their answer, one quantity
boxed, ε 1e-9): of 4,053 boxes of a circle and an ellipse that answer with nothing
open, 2 hold a member that refuses, and of 3,654 of two ellipses, 6. None among 5,504
of two circles and 8,221 of a conic against itself moved. A line and a conic does it too
(below), though none of 16,115 did in this draw.
At ε 1e-6 one box of two ellipses does, and at 1.37e-12 one of a circle and an ellipse.
Main answers the same poses the same way.

- **Seven of the eight are this touch**: `Touch`, just past an arc's end.
- **The eighth is a crossing** 1e-8 m before an arc's start. The box's piece about it is
  refused and lies off the arc, so the box answers. The member places the root, reads it
  on both spans, and refuses on `CarrierRead::Straddle`.

**In four of the eight the box's middle answers** and members at an edge refuse. So the
driver would certify that leaf, and a value inside it does not build. In the other four
the middle refuses too, and no such leaf is certified. One of the first four:

| | |
|---|---|
| first ellipse, centre | (-1.9663894319236235 sin t, 1.9663894319236235 cos t, 0), axis z |
| first ellipse, semi-axes | 1.9663894319236235 along (sin t, -cos t, 0), and 0.1667179100781082 of that |
| first ellipse, span | -2.3737963904749413 to 0.26861406369145285 |
| second ellipse, centre | (-0.4364664718310441, 0.09904416017185658, 0), axis z |
| second ellipse, semi-axes | 0.7936119626927921 along (-0.9975781239461147, 0.06955491804430519, 0), 0.08243557864676457 |
| second ellipse, span | 0.3919968676425878 to 2.160251122611582 |

`t` is boxed: 8.296090486052418e-7 ± 1.3760071111016908e-4, the second ellipse given
first.

**A pose whose middle refuses**, at ε 1e-9, the ellipse given first:

| | |
|---|---|
| ellipse, centre | (0, 0.13117917114421013, 0), axis z |
| ellipse, semi-axes | 0.13117917114421013 along -y, 0.027629606488716554 |
| ellipse, span | -2.179282468230847 to -0.00045328689853862893 |
| circle, radius `r` | 0.3987160231701608, axis z, zero direction (sin t, -cos t, 0) with `t` 7.55354864048352e-7 |
| circle, centre | (-r sin t, d + r cos t, 8.491458678703817e-10) |
| circle, span | -0.682184831973502 to -7.697802302807958e-6 |

`d` is boxed: 8.058741059738541e-10 ± 3.1505214480814973e-10. The members at the
box's two ends answer no meeting, and the middle refuses.

**No body shows one yet, so it is P2.** A leaf about such a pose whose middle answers could
certify over a value that does not build. A body that does it makes this row P1.

## A line and a conic do it too, by other readings (2026-12-30, the reviews of PR 12220)

**A line and a circle**, whose **middle answers**. A member refuses with `Unsettled::Meter` of `EdgePairPose::Basin`: over the box
`Basin` decides Positive, and at that member Negative. That is no touch cut short, and its
cause was not traced. At ε 1e-9, in space, main alike:

| | |
|---|---|
| line | along x through the origin, 2.2314807382345e-8 to 2.7013520295467517 |
| circle, a point of it | (0, 0, -1.3692657582970895e-8) |
| circle, its tangent there | turned by 0.0011435314937706753, its plane rolled by 1.489861238436141 |
| circle, its centre | 1.1462665988480332 from that point, on the inner side |
| circle, span | -0.0002871347003718186 to 0.7817346933192527 |
| boxed | the radius, by 1.5854006960111775e-6 ± 4.685207096752332e-10 |

**A line and an ellipse**, whose **middle answers**: 2 of 519 boxes that answer with nothing
open. The box says no meeting. The low end refuses on `MeetRead::Window`, and the middle and
the high end answer. At ε 1e-6, in space:

| | |
|---|---|
| line | along x, -0.8831 to -2.67e-6 |
| ellipse, semi-axes | 48.07598122513082, and 0.4286699535555143 of that |
| ellipse, its point at 0.8909550046834505 | (9.47e-7, -2.412e-4, z) |
| ellipse, its tangent there | rises 0.003375 out of the line's plane |
| boxed | z, -9.078e-7 to 4.847e-7 |

## A cure to try

Offer the walk the arc's two ends as cuts, where the residual is definite there.
A piece is then on the arc or off it at the box and at its member alike. The walk
is shared with the curves that meet a surface, whose pins would be read again.

**Closes when** the four poses are rows that hold the box to its members.
