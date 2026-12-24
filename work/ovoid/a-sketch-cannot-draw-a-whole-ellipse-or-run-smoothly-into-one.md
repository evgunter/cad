---
id: a-sketch-cannot-draw-a-whole-ellipse-or-run-smoothly-into-one
kind: issue
title: A sketch cannot draw a whole ellipse, nor run smoothly into an ellipse arc from the leg before it
status: open
opened: 2026-12-24
priority: P1
cost: M
design: true
refs: [an-ovoid-cannot-be-authored, ellipse-to-draws-the-stretched-circle-from-a-point-tip, the-egg-and-the-elliptic-prism-meet-the-bar]
---

Found by the `ellipse_to` lane's first check, 2026-12-24. It ran the
shapes on a circle's `Center` arcs in place of stretched ones, since the
verb did not exist yet: the junction reads only end tangents and arms.

A sketch's one ellipse leg is
`ellipse_to(Stretched { c, along, factor, winding, p })` (Ev, PR 7289). Its
data fix its own departure, so a smooth joint into it is refused
(`JunctionTurnWithinTolerance`), and only a joint out of one can be smooth.
A loop's seam can take one more, by arriving at `Start` tangent.

**What cannot be drawn:**

- a whole ellipse. As one leg from the entry back to `Start` it is refused,
  because the tip and the target are one point
  (`order::a_closing_arc_leaves_its_entry`). As two or more arcs, every
  joint is a smooth joint into an ellipse arc, and the seam takes only one.
  A whole circle has `circle(c, r)`. So nobody can draw an elliptic prism
  or an elliptic hole, though the profile format stores a whole ellipse as
  one segment;
- any loop with two or more smooth joints into ellipse arcs: the half
  section of a hollow vessel with a 2:1 head at each end, or a slot with
  elliptic ends;
- a cylinder's wall and then its elliptic head, in that order. The other
  order works.

**What can:** the lily bud either way round, half an ellipse and its chord,
a head and then its wall, and a solid vessel with two heads if the loop
starts at a joint of wall and head.

`circle` and the arcs that take a heading are the legs to compare with
(`docs/PATHS-DESIGN.md`, section 2). PR 7451 left the smooth joint open as
its question 3.
