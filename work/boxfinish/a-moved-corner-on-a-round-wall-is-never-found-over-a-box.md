---
id: a-moved-corner-on-a-round-wall-is-never-found-over-a-box
kind: issue
title: A moved corner on a round wall is never found over a box: each Newton step widens its root, so no offset of one certifies
status: open
opened: 2026-12-27
priority: P1
cost: M
---

**What happens.** A moved corner is a Newton's root of the wall's implicit form along its edge (`analytic_root`,
`crates/topo/src/offset_derive.rs`): 24 steps `t - f/(g·d)` at the caller's scalar. Over a box each step reads `t` twice, so the enclosure can
double at every one, and the check at the end that the corner is on the wall (`OffsetDeriveRead::CornerOnSurface`) is left open.

**Measured (2026-12-27, ε 1e-9):** a line along `x` at height `z` over a cylinder of radius 1 about `y`, the root sought from its own place,
with the wall's place, its radius or the line's height moving by ±`w`. `Interval` and `Sym<Interval>` alike:

| `z` | `w` = 0 | 1e-13 to 1e-9 | 1e-7 and up |
|---|---|---|---|
| 0 | the root, exactly | open | open, or a graze |
| 0.5, 0.95, 0.9999 | open | open, or a graze | open, or a graze |

So it answers over no box at all, one of no width included where the numbers round. A shell or an offset that roots a corner on a round wall
certifies over no box, whatever moves in the document. A corner that is transported, or lies on planes alone, does not come this way.

**What may cure it.** Seek the root at the box's middles, off the record, then bound it over the box with one step from that point, `t0 -
f(t0)/(g·d over the stretch)`, which reads no wide number twice. That shows a root of every member in the stretch, so nothing is left for a
distance to say, which over a box wider than the band never reads Zero. A line on a cylinder, a sphere or a plane has its roots in closed form.

**It hides others.** The sense of the old corner (`CornerSense`) and the touch about the root (`touches_about`) are asked after it, so what
they leave undecided over a box is not reached today: see
`work/boxfinish/an-offset-corner-drops-an-undecided-sense-of-its-crossing.md`.

**Done** when the corner of a shelled block with a round pocket is found over a box, and its members' lie in it.
