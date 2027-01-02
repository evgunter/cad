---
id: no-merge-row-goes-red-where-only-the-free-end-of-a-rings-last-edge-is-asked
kind: issue
title: No row through the merge goes red where only the free end of a ring's last edge is asked for the chart's pole
status: open
opened: 2026-12-29
priority: P2
---

## What

`Body::plan_strut_prune` (`crates/topo/src/strut.rs`) asks both ends of an edge
that is alone on its ring whether the face's chart needs a vertex there
(`Body::chart_spares_vertex`): both go with it. No row that runs the whole merge
holds that both are asked. Two mutants of that line:

- **one-end-free**: only the end it is asked by (`free`) is read;
- **one-end-other**: only the other end is, of a lone edge.

A row was written for them, `an_island_with_a_corner_on_the_pole_stays`, at
`799d5784e91` in `crates/topo/tests/check_12_is_what_the_merge_leaves.rs`: a dome
poled inside its cap, a triangle cut out of the cap by two meridians and a
parallel with one corner on the pole, drawn both ways round, and the same island
under a sphere poled on the rim. It passes at ε 1e-6, 1e-9 and 1.37e-12. Under
*one-end-other* it is red at each. Under *one-end-free* it passes at each. So it
was taken out again in the next commit.

Why it passes there is not traced: the way round it is drawn does not put the
pole at the other end of the edge that goes last, or another reading of the merge
keeps the island with the same reason. Under *one-end-other* one does, as
`PeriodClosure`.

`strut::tests::a_ring_of_one_edge_goes_unless_the_chart_needs_an_end` asks the
plan itself by each half, with the pole at one end, so it should be red under
both. It was not run under these two by name.

An island whose one vertex is the pole, its rim a single closed edge, is no pose
for this: that edge has no image in the chart (`LaneGap::Pose`), so no finished
body holds it.

## Done when

A row through `merge_coplanar_faces`, on a finished body, is red under each of
the two, or it is shown that the merge never asks a last edge by its pole's
other end.
