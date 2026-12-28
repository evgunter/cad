---
id: the-covers-want-is-taken-few-ulps-in-at-each-end
kind: issue
title: inward takes the cover's want few_ulps in at each end, a slack the corner readings keep
status: closed
opened: 2026-12-19
closed: 2026-12-28
pr: 12086
priority: P1
cost: M
---


## Finding

Found by ONEROUND's corner-readings unit, which reads every other chart
comparison of `crates/topo/src/injective.rs` three ways and keeps this
one slack.

`crates/topo/src/injective.rs`, `fn inward`: it takes the cover's want
`few_ulps` in at each end before `covered` reads it against an edge's
ranges, so an edge stopping within `few_ulps` of the cell's side covers
it. The reach no longer reads `inward` (it reads what an edge certainly
covers, `EndsAt::Near`); the cover does. The corner-readings prototype kept
it (`SLACK2`) with the vacuous touch.

## What closes it

The cover read three ways (an edge's end enclosure against the cell's
side), with every row the prototype's `SLACK2` turned green still green.

## Closed (PR 12086)

`inward` is gone, and no count of ulps is left at a side's end. An edge covers a
side's end only where it certainly reaches it, or by name: its own vertex's joint,
moved whole by a turn and measured there; every reading of that vertex, across a
seam too; a pole or an apex it ends at. Two ranges join at one stored place or one
vertex, and never for being near.

**What the slack was worth.** Taken out alone, on main `7433b5c4e8b`, it refused three
honest bodies, all in the slow set: the wedge through a collar mirrored (at 1e-9 and at
the least ε), and two of the reflex-corner bodies at the least ε. Each held a cell that
runs a rounding past a corner of the face, or past one of a vertex's two readings.

**What it certified wrongly, on faces stated by hand**: a crossing in the strip past a
shared edge's end, up to 8 ulps of the azimuth wide. In metres that passes a joint's `4ε`
from a radius of 2,250 km at `u = 1`, and near `u = 2π` from about 360 km at ε 1e-9 and
490 m at the least ε. The cell beside it never certified, in 288 poses, so no whole body
is known that it let through; none was walked.
