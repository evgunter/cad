---
id: two-edges-tens-of-bands-apart-over-a-metre-are-undecided-on-a-round-wall
kind: issue
title: two edges of a round wall that stand 14 to 150 bands apart over a metre are undecided: the search runs out
status: open
opened: 2026-12-29
priority: P3
---


## Finding

Check 9's loop arm shows two edges apart by cutting both into pieces short
enough to part (`crates/geom-brep/src/curve_pair/beside.rs`). The nearer the two
and the longer the stretch, the more pieces it takes, and the search has a
fixed number of visits. Past it the pair is `Unsettled(Exhausted)` and the loop
is refused `LoopSelfMeetingUndecided`. At the default ε that is a gap under 2 µm
over a metre.

- A slot 14 ε wide and 0.6 m long across a ball's seam. The ball's side is
  unread there too, so the body is refused either way
  (`seam_region_cover_census::a_slot_in_the_band_is_refused_across_a_seam_as_it_is_inside_a_face`).
  A slot of 30 ε finishes at an ε of 1e-9 and of 1e-6. At the least ε
  (1.37e-12, a gap of 4e-11 m) it is refused for this alone, and finished
  before the arm read curved faces. So is one of 2000 ε there, 2.7e-9 m: the
  gap that runs the search out goes by the length, and not by ε.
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
