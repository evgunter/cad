---
id: what-a-question-holds-of-its-splines-has-no-bound-of-its-own
kind: issue
title: What an embedding question holds of its splines' readings has no bound of its own
status: open
opened: 2026-12-29
priority: P3
cost: M
---

## Finding

From the review of PR 12091 (EMBEDGATE, 2026-12-29). A question keeps three
kinds of reading for as long as it lives, and none is bounded by the question:

- a chart row's boxes and rates (`crates/geom-brep/src/pcurve_cache/held_row.rs`,
  `ROOM`): 14,336 of each a row, some 2 MB, and a row for each face an edge is
  on, so 0.8 GB at a hundred fitted edges if every table filled;
- a spline edge's restrictions (`geom::NurbsCurve3::with_span_memo`): never
  trimmed, but for two of its tables with a room of their own, a piece's ball
  (1,024) and a window's hull (16);
- a spline chart's readings (`geom::NurbsSurface::with_rect_memo`): never
  trimmed.

What keeps them small is how many readings the walk asks for. A ball less ten
thin rods, forty fitted edges, holds 110,939 chart readings at once at the
most, and the process peaks at 206 MB where it peaks at 180 with only the 64
pieces of each span kept (ε 1e-9). About 2,800 a fitted edge there, and the
same at sixteen edges. No body near the pair budget with many fitted edges has
been measured.

## What is needed

One room for all that a question holds, shared by the three, and what happens
past it. The tables would then be one type too: `HeldRow`'s `Readings`, `geom`'s
`memo::Table` and `geom-brep`'s `memo::Memo` are three spellings of a map from
a range's bits, with a room, with none, and with a room and for one thread. Not worth it before a body is found that holds much more than this.
