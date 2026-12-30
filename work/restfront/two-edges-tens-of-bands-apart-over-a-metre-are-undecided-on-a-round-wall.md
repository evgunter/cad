---
id: two-edges-tens-of-bands-apart-over-a-metre-are-undecided-on-a-round-wall
kind: issue
title: two edges of a round wall that stand tens of bands apart over a metre are undecided: the search runs out
status: open
opened: 2026-12-29
priority: P3
---


## Finding

Check 9's loop arm shows two edges apart by cutting both into pieces short
enough to part (`crates/geom-brep/src/curve_pair/beside.rs`). The nearer the two
and the longer the stretch, the more pieces it takes, and the search has a
fixed number of readings, 2^16 (`PAIR_VISITS`,
`crates/geom-brep/src/curve_pair/apart/nets.rs`). Past it the pair is
`Unsettled(Exhausted)` and the loop is refused `LoopSelfMeetingUndecided`. What
runs it out goes by the gap against the length, and not by ε.

- A slot across a ball's seam, 0.6 m long, at the least ε (1.37e-12). Of 1 nm,
  2.7 nm and 10 nm it finishes. Of 41 pm and 137 pm, 30 and 100 ε, it is
  refused for this alone, and finished before the arm read curved faces. At an
  ε of 1e-9 and of 1e-6 a slot of 30 ε finishes. One of 14 ε has the ball's
  side unread too, so it is refused either way
  (`seam_region_cover_census::a_slot_in_the_band_is_refused_across_a_seam_as_it_is_inside_a_face`).
- Two edges that stay 30 to 150 escalations apart over a metre of a donut's
  wall, on a body, and the same as bare pairs on a sphere and on long spline
  walls (PR 11603's second review).
- Two edges that leave a cusp and stay in each other's band over a metre
  (`edges_of_a_curved_face_that_meet::a_dip_beside_a_cusp_refuses_on_an_edge_read_in_parts`,
  asked at a coarse ε for this reason).

Before the arm read curved faces, such a body finished. It refuses, and never
passes a crossing.

## What a fix needs

Pieces that bend together: the gap of two near edges of one bend is read off
their difference and not off a box of each, so that a piece's length is bounded
by how the gap turns and not by how the edges do.
