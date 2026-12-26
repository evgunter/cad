---
id: a-draft-beside-a-spline-face-takes-minutes
kind: issue
title: A draft of a wall that crosses a spline face takes minutes
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P3
cost: H
---


`topo::draft_faces` drafts a wall with a spline-walled hole through it to
its closed form, and takes about five minutes over it: 310 s for the whole
of `draft_curved_neighbours::a_spline_walled_hole_matches_its_closed_form`
(`crates/sweep/tests/draft_curved_neighbours.rs`) at opt 2, beside other
work, and 1855 s unoptimised. At opt 2 a ring-shaped groove takes 20 s and
a round hole about one.

## Closed

The time was in one kind of pair: a flat wall that holds, on the far side of
the part from the drafted one, against each of the hole's four spline faces.
Each took 60 to 76 s in the clearance engine, 272 s of the whole. The
drafted wall against the same faces took 1.1 s each, and two spline faces
against each other 0.75 s.

`draft::stood_apart` (`crates/topo/src/draft.rs`) now answers such a pair
without the engine. A face that holds gains only points between a drafted
wall's two planes, so a flat face whose outline is on one side of both
gained none, and it stood clear of the other face before. The same row takes
13 s at opt 3.
