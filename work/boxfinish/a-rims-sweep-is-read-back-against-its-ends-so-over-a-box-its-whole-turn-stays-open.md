---
id: a-rims-sweep-is-read-back-against-its-ends-so-over-a-box-its-whole-turn-stays-open
kind: issue
title: A loop's whole turn is checked through the sine and cosine of each edge's sweep, and where the sweep runs between atan2 angles the miss is zero at every member and the box squared over the box, so a finished union refuses on its volume
status: open
opened: 2026-12-24
priority: P2
cost: M
---

What stops a disc standing on another of its radius and turned, once it builds: with
the prototype rule of
`work/boxfinish/a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box`,
one witness for a shared run and the window's clip, the union of the stacked halves
goes through and is refused at its finish, `VolumeUncomputable`, on
`ChartLoopRead::LoopWhole`.

| box on the turn, 0.7 rad | the reading, slack taken off |
|---|---|
| ±1e-4 | `[0, 2.0e-7]` |
| ±1e-3 | `[0, 2.0e-5]` |
| ±1e-2 | `[0, 2.0e-3]` |

**What is read** (`crates/geom-brep/src/props/closure.rs`, `EdgeTurn::new`): the angle
by which an edge's sweep misses carrying its start's direction onto its end's, an
`atan2` of `cross·cos(sweep) − dot·sin(sweep)` over `dot·cos(sweep) + cross·sin(sweep)`.
The rim was split at the other disc's vertex, so its sweep is a difference of angles
that are `atan2`s, and its ends are the points at those angles. The miss is zero at
every member. Over the box it reads the box squared, as every remainder of the conic
row does. That the forms do not reduce here for want of the angle sum is inferred
from the size, not traced to a term.

It is not the cause of
`a-window-held-to-a-span-answers-the-hull-of-its-two-ends-over-a-box`: nothing here
is named two ways, and no end is chosen.

**What may cure it.** An edge whose sweep agrees with its own ends by construction says
so and is asked nothing (`EdgeTurn::exact`). A sweep between an edge's own stored
parameters, whose ends are the carrier's points at them, may be such a one. What it
would then not catch is a vertex that is off its carrier's end, which the edge's own
certificate reads.

**Done** when the union above is measured over ±1e-3.
