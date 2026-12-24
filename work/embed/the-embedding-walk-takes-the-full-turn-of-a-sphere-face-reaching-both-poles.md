---
id: the-embedding-walk-takes-the-full-turn-of-a-sphere-face-reaching-both-poles
kind: issue
title: The embedding walk's window of a sphere face reaching both poles is the whole turn, though the chart window now narrows its azimuth
status: open
opened: 2026-12-23
priority: P4
cost: M
---

Found by `boxes/one-chart-window`.

**What.** `cover::PeriodicChartWindow::sphere` narrows `u` with a cap at
each pole the face reaches, both included. `clearance::window_of` carries
one cap (`Cap { north, outset }`), so it takes the whole turn where both
are reached. A pole-to-pole wedge is then walked over the whole ball's
turn. The window is a superset either way: this costs cells, never an
answer.

**The shape of a fix.** `Cap` for each end, and the readers that ask
`north` ask of the cell's own end.
