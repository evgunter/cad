---
id: a-refused-touch-is-on-or-off-the-arc-by-where-the-walk-cut
kind: issue
title: Two conics' refused touch beside an arc's end is on the arc or off it by where the walk cut, so a box answers no meeting where a member refuses
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by the member check of PR 10980 (2026-12-26). Main at `8c4785e1ff` answers
the same pose the same way.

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
member. It is the member that refuses for nothing. But
`curve_pair`'s module docs ("What the record holds") ask that every member of
such a box answers.

One box did so, of 13,300 that answered with nothing open at ε = 1e-9, and none
of 29,938 at 1e-6 and 1.37e-12. The middle of it refuses too, so the driver would
not certify that leaf: its witness does not build. A box whose middle answers and
whose edge refuses is not ruled out.

**The pose**, at ε 1e-9, the ellipse given first:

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

## A cure to try

Offer the walk the arc's two ends as cuts, where the residual is definite there.
A piece is then on the arc or off it at the box and at its member alike. The walk
is shared with the curves that meet a surface, whose pins would be read again.

**Closes when** the pose is a row that holds the box to its members.
