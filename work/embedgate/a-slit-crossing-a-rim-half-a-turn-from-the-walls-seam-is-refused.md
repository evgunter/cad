---
id: a-slit-crossing-a-rim-half-a-turn-from-the-walls-seam-is-refused
kind: issue
title: A valid slit across the rim of a seamed cylinder wall is refused Uncertified Departure where its ruling is half a turn from the seam
status: open
opened: 2026-12-28
priority: P2
cost: M
---


## Finding

A valid body, found by a review of PR 12004: the unit drum with a seam on its wall
(`test_support_fixtures::seamed_drum`, the seam at azimuth 0) and a parallelepiped with one
edge on the ruling at azimuth π, from height 0.3 to 1.4, across the top rim. Its other two
edges are `(-0.3, 0.2, -0.05)` and `(-0.3, -0.2, 0.08)`. The records confirm and the sides read.
The question refuses `Uncertified { Departure }`, the wall against a face of the part, at the
slit's edge.

- It is so at radius 0.3, 1 and 2, turned or not, across either rim, and up to 1e-8 from π at
  ε = 1e-9. At 1e-7 it passes.
- It passes on the drum with no seam, and where the slit ends inside the wall or on its rim.

An exact half turn from the seam is what a user draws.

## Cause, traced

The wall's window is one turn from half a turn off its seam: `u` in `[π, 3π]`. The slit's
ruling is at both its ends, so **every cell there holds the slit on its side** and only one side
of the wall. The largest does too: no cell holds the slit inside it. `injective::present_two_sides`
refuses each of them, `Local(None)`, down to `u` in `[π, π + 9.5e-9]` and
`[3π - 1.8e-8, 3π - 9e-9]`, where the walk stops. Away from the crossing the cylinder's own
carrier signs the pair and that reading is not needed. At the crossing the partner's rim runs
on past the vertex, and nothing else reads it.

The likely spot, not checked: the slit's ruling is an enclosure a few ulps wide, so the part on
the side that is out of the cell is not empty but a strip that wide, and no reader takes it.

## Fix

- Either give a full turn's window a little more than a turn, so that the slit is inside a cell
  at one end or the other. A larger window only asks more, and the cost is one lap's margin.
- Or read a part no wider than the slit's own enclosure. The points in it are on the wall's
  other side, so they can't be left out without an argument that names the concession.

A vertex or a tied edge on the window's ends may meet the same.
