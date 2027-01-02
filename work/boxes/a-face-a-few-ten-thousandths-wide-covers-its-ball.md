---
id: a-face-a-few-ten-thousandths-wide-covers-its-ball
kind: issue
title: A face a few ten-thousandths of its carrier's radius wide covers its whole carrier: its loop's side is not decided in the stretches it is given
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found by a review of PR 10437 (`boxes/tilted-circle`).

**What.** A face's chart window needs its loop's side, and
`topo::cover`'s `stretches::area_sense` reads it off the loop's area, give
or take a slack for each stretch of its images. A loop round too little area
for its length is not decided in the `STRETCHES` (512) it may be cut
into, and the face keeps its whole ball or tube. That is sound and only
looser.

**The boundary.** On a unit ball, over slabs between two parallel planes
and crescents between two planes that turn by a little, at three tilts
and two offsets: every one `7e-4` wide or more reads its window, some do
down to `1.5e-4`, and none at `1e-4`. The slack left falls as the square of
the count, so a face half as wide asks for 1.4 times the stretches. A circle
near a pole asks for more, since its azimuth turns faster there.

**What it costs.** Such a face pays for every stretch: 1.8 to 3.1 ms a
cover read in an unoptimized build, against 0.07 to 0.3 ms for a small
tilted cap.

**Leads.** The bound is reached by a stretch with one bend, so it cannot
fall by a factor for a rate box alone. A smooth image's own area over a
stretch, closed form for a circle's or bounded by a second rate, would fall
faster than the square. Or the two long sides of a thin face, read
against each other: neither is far from the other, and the area is the
gap between them.

**Done when** a slab and a crescent `1e-5` of the radius wide read their
windows at a cost near an ordinary cap's, or this is shown not to be worth it
on the slivers that booleans leave.

## Since the window asks `chart_side` (2027-01-02)

What the area leaves unread is now read at a point clear of every edge
(`spline_trim::chart_side`), down to about two bands across, so such a face
reads its window. `STRETCHES` is 64, and its remainder costs one search for that
point. What is left is the cost against an ordinary cap's, for the slab and
the crescent `1e-5` wide that *Done when* names.
