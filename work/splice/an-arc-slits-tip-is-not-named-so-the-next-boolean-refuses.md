---
id: an-arc-slits-tip-is-not-named-so-the-next-boolean-refuses
kind: issue
title: a slit whose two edges are arcs has a tip that SlitTips does not name, so a next Boolean on it refuses a straight corner or an unread self-touch
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## What

Legal operands, at ε 1e-9:

- `W`: the cylinder of radius 1 and height 1.
- `B`: a V revolved about the same axis by part of a turn, its apex on the wall at
  height 0.5. Its apex arc lies in the wall, so `W ∖ B` slits the wall along an arc.
- `C`: a box that cuts through the slit's middle or an end of it.

`W ∖ B` builds. Of 1,440 operations of `W ∖ B` with a `C`
(60 arcs, four boxes each, `∪`, `∩` and `∖` in both orders), 210 refuse
`Escalated(Corner(Straight { full_circle: false }))` at a margin of 0, and 150 refuse
`SelfTouchUnread { why: Curved(Unreadable) }`.

## Why

`SlitTips::of` (`crates/topo/src/sector_shape.rs`) names the tip of a slit from
`census::shared_segments`, which pairs **line** edges alone: two lines through two
points are one segment, and two arcs through them need not be. So the corner at an
arc slit's tip, which is a full turn, is read by its two tangents, which make a
straight line of no angle.

No operation is lost by it: before a curved face took a slit, `W ∖ B` itself refused.
Every refusal has a type, and no volume was wrong.

## What closes it

The structure that names an arc's two edges as one locus: the edge–edge record that
the parting mints for them, or their one carrier with their two shared points, read
where `shared_segments` reads two lines.
