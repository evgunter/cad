---
id: a-chords-witness-and-incidence-are-read-at-a-point-though-the-chord-shows-its-height-by-its-start-and-rise
kind: issue
title: A straight edge's witness, chart incidence and plane ends are read at a point, and seven draws in 1,455 stay undecided that its start and rise would decide
status: open
opened: 2026-12-24
priority: P2
cost: M
---

PR 10113 read three things of a straight edge on a plane by the height of the
line's start and its rise, met with the height of the point: the witness at
its middle (`geom_brep::certify`, check 5), a line's incidence with its chart
(`pcurve_cache.rs`, `line_incidence`, asked where the line stands as well as in
its own frame) and its two ends (`edge_nurbs.rs`, `line_plane_ends`). That PR
is closed, since it was written for a line that edges no longer store.

**What they are worth**, measured over `Sym<Interval>` on 1,455 random splits
and booleans of a box-like block, each over a box on one of its dimensions,
with every edge a chord:

| readings | certify | against main |
|---|---|---|
| main's | 1,168 | |
| all of that PR's | 1,182 | none lost, 14 gained |
| all but these three | 1,175 | none lost, 7 gained |

The other seven come from reading a line's height at the certificate's samples
the same way.

The readings are on `boxfinish/an-edge-keeps-its-line`, and each can be
switched off on `boxfinish/probe-held-line-readings` at `e8edcba51b` (a probe,
never to merge), which has the draws too.

**Done** when a draw that they gain is a row, and the readings are in, or when
this is closed because another reading of a line on a plane gains the same.
