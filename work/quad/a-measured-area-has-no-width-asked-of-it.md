---
id: a-measured-area-has-no-width-asked-of-it
kind: issue
title: A measured area may be a hundred thousand times too wide, and nothing asks for less or says so
status: open
opened: 2026-12-24
priority: P1
cost: M
design: true
---


Left over from
`a-resolution-is-met-by-a-volume-metered-at-the-middle-of-a-wide-area` (LATHE,
PR 10431). It is main's.

A resolution asks for a width of the volume. The area comes back beside it with
whatever width the lanes gave it, in `area_pad`, and `stop` says nothing of it.
On an ordinary wall that is about 1.5% (6.346 ± 0.095). On the walls with steep
weights in that row it is ±1.7e6 m² to ±1.2e12 m² for 6.35, on main and with
the PR alike, under `Stop::Met`.

The patch lanes read a face's area once a call, by a rule that no later round
narrows (`AreaRounds::Held`), so going on does not help there.

## What it asks

A decision first: whether a measurement states a width for the area too, in
what measure (`[tolerance.measure]`'s resolution is a displacement of the
boundary, which an area's width is not), and what the answer is where the
lane cannot reach it. Then an area rule that narrows by the round.
