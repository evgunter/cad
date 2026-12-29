---
id: of-two-conics-the-seconds-arc-about-a-touch-is-the-feet-of-the-firsts
kind: unit
title: Of two conics that touch, the second's arc is the feet of the first's, so a kiss with a slanted ellipse can read as shared material
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P1
branch: ovoid/touch-second-arc
cost: M
pr: 10788
---

Found in the second and third reads of `ovoid/meeting-kind` (PR 10332).
Main before that PR gives the same wrong answer.

A touch gives the places where each curve stands clear of the other
(`curve_pair::Parting::ends`). A line and a conic have each their own
(`line_clear_of`). Of two conics (`contact` in
`crates/geom-brep/src/curve_pair/pose.rs`) the ends are solved on the first,
and the second's are their feet. Those are not where the second stands
clear:

- **Beside a slanted ellipse** that touches near its tip, the ellipse comes
  round, and the foot of its far end can lie on the wrong side of the touch,
  or short of a place still in the band. A circle and an ellipse are always
  solved on the ellipse and swapped (`Arm::CircleEllipse`), so the circle's
  ends are feet whichever is asked first.
- **Beside a circle of radius below the escalation `e`**, both ends are its
  far side, whose foot is the touch itself, so the second's arc has no
  length. For two circles the second's ends stood inside the band beside one
  of up to `41ε`, and places within `ε` were left out up to `11.6ε`.

**What reads it.** `touch_arc::holding` places a midpoint in the arc or
out of it. One that is wrongly out is read by its tangents, and the kiss
reads as shared material: `face_interiors_meet` says `Ok(true)` and the
census `SameSideInterference`. It is loud, and refuses a right body.

**The poses.** A unit arc, and a small ellipse of semi-axes `a` and `b` that
kisses it from outside at the ellipse's angle `θ`. The arc's middle is off
the touch by:

| a | b | θ | middle off the touch |
|---|---|---|---|
| 3036.6ε | 101.9ε | 0.0312 | 2.888ε |
| 558.0ε | 26.4ε | 2.8055 | -17.476ε |
| 199.6ε | 18.6ε | 0.4078 | 11.719ε |

Of 1,164 such pairs that are apart, 12 read as shared, in both orders, at
ε 1e-9, and 10 at 1e-4 (`w9_an_arcs_midpoint_by_a_small_ellipse` on
`ovoid/review-meeting-kind-w9`, `0d8d77071f`). Two circles gave no wrong
answer, since the census asks with the midpoint's own edge first: 200 kisses
of a unit piece with one of `10.02ε` to `12ε`, the unit edge's midpoint `0`
to `6ε` off the touch, never read as shared.

**The corners by the touch read it too.** `touch_arc::shares` takes an edge
that stops short of the arc's end as stopping in the arc (`parts`), so an end in
the wrong place can say that two edges run together where they part. The review
of PR 10814 found 52 wrong of about 33,700 readings of four edges about a tight
touch, the point in the arc on both curves.

**A fix.** Solve the second's ends on the second, as `line_clear_of` does
for a line: in closed form for two circles, and for an ellipse by the same
subdivision with the roles swapped.

**Done when** each end stands `2e` off the other curve, or as far as its own
curve gets, for a small circle and a thin ellipse as the first of two
conics, and the three poses above read as sharing nothing in both orders.

## Closed (2026-12-26, PR 10788)

Each conic has its own arc, solved along it: two circles in closed form, and
any other two conics by a search along each
(`crates/geom-brep/src/curve_pair/parted.rs`). Each end is proved past `e`
off, and stands `2e` off or as far as its curve gets before it comes back
into the band. A touch of which either curve never leaves the band is
`Undecided`.
The three poses read as
sharing nothing in both orders
(`an_arcs_midpoint_by_a_slanted_ellipse_answers_as_the_touch` in
`crates/topo/src/census.rs`).

That row cuts the ellipse evenly about the touch. Under the review probe's
own cut, 11 of its 12 wrong pairs now read `Undecided`, two of the three
poses among them. The ellipse's own midpoint there stands between `ε` and
`10ε` off the arc, in the band's gap, and the reading refuses it as it did
before.
