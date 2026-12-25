---
id: the-edge-join-rereads-every-vertex-after-each-join
kind: issue
title: The edge join rebuilds its pass and rereads every earlier vertex after each join
status: open
opened: 2026-12-25
priority: P4
cost: M
---

Found by inspection of `crates/topo/src/boolean/edge_join.rs`, 2026-12-25.
Not measured, and no body is known to be slow for it.

## What

`join_all` joins one vertex per turn of its loop. Each turn:

- rebuilds `Pass::of` (`edge_join.rs:550`), two `BTreeMap`/`BTreeSet`
  passes over every half-edge and vertex of the body;
- asks `joinable` of the vertices from the first in arena order, up to the
  next that joins, so every earlier vertex that was refused is asked again.

A body with V vertices of which k join costs O(k x V), where one walk
finds the candidates. `within` narrows which vertices are asked, but not
`Pass::of`. It is the shape `work/perf/plan.md` lists for `merge_group`
("rescans the edge arena per kill"), at a loop the plan does not list.
`work/shell/an-offset-doors-trailing-join-sweeps-tier-1-per-kill.md`
(closed) took the tier-1 sweep out of this loop, and left the rescan.

## What a fix has to keep

- The loop is a fixpoint: each join is read on the body the last one left
  (its own comment). A join replaces an edge that other vertices end on, so
  it can change those vertices' answers. A worklist has to ask again at
  least the merged edge's two ends, and whatever else `joinable` reads
  through that edge, its faces or a shared point key.
- Which vertex joins first, and so which edge key survives, follows arena
  order today.
- Each `joinable` reading is a recorded decision, so asking less changes
  the k-stats log.

Whether a refused vertex away from the join can become joinable was not
worked out. That decides how small the worklist can be.

## Done when

A join of k vertices asks each vertex a number of times that does not grow
with k, pinned by a count, or a measurement here shows the rescan is not
worth removing.
