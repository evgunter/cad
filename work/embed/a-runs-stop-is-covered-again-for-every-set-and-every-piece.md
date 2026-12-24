---
id: a-runs-stop-is-covered-again-for-every-set-and-every-piece
kind: issue
title: A trim edge is covered again for every set a face's placement runs to it, which is most of a rest's time beside a spline
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P0
cost: E
pr: 10105
branch: embed/a-stops-start-is-kept
---

**Why P0** (EMBED orchestrator, 2026-12-23): the rest ask's bar on the tour
waits on it, and valid bodies' refusals wait on the rest ask.

**Review tier: single, style, letter S** (EMBED orchestrator, 2026-12-23,
before any draw): no bracket moves, so what is reviewed is where the kept
thing lives and that it cannot go stale.

**What happened.** `clears_every_stop` (`crates/topo/src/cell_region.rs`) made
a new near run for each set and each stop, and each run covered the stop's
whole edge again, and the piece the set is read about again, though neither
changes. A spline's cover reads every one of its spans. The sets of one rest,
and of one head, are asked of the same stops tens of times.

**Measured** with the rest ask wired (`embed/rest-ask-scratch`, f64, opt level
1), over the slow rests that clear:

| Rest | Seconds | Runs to a spline stop | Runs to other stops |
|---|---|---|---|
| Circle on its own cylinder, two splines in the trim (12) | 3.2 to 6.6 | 80 to 160, 92 to 96% of the time | 600 to 840, 0.1 s |
| Spline on a cylinder, the same faces (11) | 4.5 to 7.3 | 42 to 82, 35 to 42% | 272 to 472, 1.6 to 2.7 s |
| Circle on its own torus, one spline in the trim (1) | 5.7 | 44, 5.1 s | 408, 0.1 s |

In the second line the piece is the spline, covered again for every stop.

**Mended.** An edge as a near run reads it is one type,
`geom_brep::RunEdge`: a carrier over a span, with its cover and its start
(what a run reads of it before it is read against anything) kept beside them,
each made at the first reader that asks. A run is handed the edge and has no
other way to be told one. `topo` holds its edges as that type where a face's
boundary is lifted (`injective::Rim`, `injective::near_run::Part`,
`cell_region::BoundaryStop`) and where a set's piece is made
(`cell_region::NearPiece`), and a clone shares what is kept.

**The start is made at the first run and not where the boundary is lifted**: a
spline's start costs 30 to 120 ms at opt level 1, and a boundary is lifted for
every question its face is asked, runs or not. Rows:
`cell_region::…::a_stops_edge_is_started_at_the_first_set_run_to_it`, for the
stops and the set's piece, and
`near_run::…::an_edges_start_is_its_own_span_in_even_pieces`, a start against
its closed form.

**The same edge was read again in three more places**, which read what it
keeps now:

- a part's distance to a face (`part_distance::read_to_face`) started every
  edge of the face for every part, and again on a face with a seam
  (`distance_to_trim`). Row:
  `part_distance::rows::a_parts_reading_starts_the_edges_that_are_held`;
- the first set of a part's feet is about the whole part
  (`part_distance::near_piece`), an edge its run had started;
- a cell's ball read each edge's cover again for every cell
  (`cell_region::clear_of_boundary`, `Ball::clear_of_edge`). It reads the one
  the edge keeps (`cover::run_edge_nearest`), which is the start's too, but on
  two kinds: a line, whose start takes no cover, and a periodic spline off its
  base turn, which a run cuts in its base turn. A spline edge's was already
  kept, by its carrier, in a form that is cheaper to ask
  (`Curve3::nearest_over`), and is still read there.

**Across questions the lifted boundary is still made anew**: a face's stops
live as long as one `RegionMemo`, so its edges are started once for each
question. A rim's edge is one for the whole walk, and its start with it.

**After** (the two builds side by side, in the table's rows): the circles on
cylinders 0.5 to 1.2 s, median 0.9 (before, in the same run, 2.8 to 6.5,
median 5.0); the splines 0.9 to 2.8 s, median 1.4 (3.4 to 6.9, 5.6); the
circle on the torus 1.3 s (4.2). The tour's 84 bodies with the rests asked,
release: 267 s from 314, 131 s of it heads (162) and 42 s rests (54), 118 s
with no rest asked. Bodies with no spline in any trim, three paired runs each,
are no dearer: a heat sink 7.4 s from 9.8, a cross lap 0.10 from 0.16.

**Every verdict and receipt is the same**: the tour's 84 lines, and the 1,480
verdicts and refusals of 74 `sweep::all` rows.
