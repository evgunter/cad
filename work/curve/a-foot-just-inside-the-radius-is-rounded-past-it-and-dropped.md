---
id: a-foot-just-inside-the-radius-is-rounded-past-it-and-dropped
kind: issue
title: NurbsSurface::invert_within settles a cell on a foot it does not answer where Newton's copy of the foot rounds past the radius
status: open
opened: 2026-12-30
priority: P3
cost: E
---

Found in the review of `perf/a-foot-on-a-cut-line-is-read-once` (the
daily speed-up). It is on main and older than that branch.

A cell proved to hold one foot at most is settled when Newton lands in it,
whether or not the foot goes into the answer. A foot whose certified
distance is past the radius does not. So where the true foot lies just
inside the radius and Newton's rounded copy just past it, the cell is
settled, the answer lacks the foot, and `unsettled` names nothing. The
reviewer's harness met at least 60 such silent empty answers on main in
some 56,000 random searches. In one of them the nearest foot is at
3.2114938440e-8 and the radius is 3.2114938476e-8. The gap is a few parts
in a billion of the radius at most.

The branch above adds six to those: main cut down the cells beside such a
foot, left some of them unsettled and so reported the patch by accident.
The branch proves those cells empty, which they are.

`carrier_image`'s `off_every_sheet` reads an empty answer with nothing
unsettled as "off the wall", so at the band's far edge a point on the wall
to the band can be told off it. No wrong body has been traced to it.

A cure: a cell whose control hull is within the radius and whose own foot
is not in the answer is not settled. It changes main's answers, so it
needs its consumers read first.

Done when such a foot is answered or its cell is reported.
