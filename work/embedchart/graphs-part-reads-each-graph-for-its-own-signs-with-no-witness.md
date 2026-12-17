---
id: graphs-part-reads-each-graph-for-its-own-signs-with-no-witness
kind: issue
title: graphs_part's per-graph guard (each graph read for its own signs) has no witness: in the one fixture family where two graphs build, the plane is signed alike under both
status: open
opened: 2026-12-15
priority: P3
cost: M
---


## Finding (2026-12-15, lane `embedchart/spiric-exit`, PR 9422; reviewer A)

`graphs_part` (`crates/topo/src/injective.rs`) parts a pair only under
one graph that signs both faces (`read_apart` per graph, `.any`). Its
witness was the tie bar's pinned refusal (`germ_plane_torus_frame`). PR
9422's `Form::Cap` lets the torus's carrier sign that plane first, so
the tie bar no longer reaches the graphs, and `graphs_of`'s doc sentence
citing it was dropped.

**The mutant nothing catches.** Reviewer A's m9 takes a face's sign
under graph `i` and its partner's under graph `j ≠ i`. It is green across
the whole topo lib (4105/4105).

**Why the remaining row cannot catch it.**
`presentation_rows::each_graph_at_a_run_is_read_for_its_own_signs` is
the only row in which two graphs build: the plane's tangent joint
against a torus crest. Its crest was scanned over 41 starting `v` in
`[0, π/2]` and widths `0.005` to `0.1`, 246 crests in all. Under every
graph that builds, the plane is signed `Positive`. Every one of the 246
reads one of three ways:
- graph 1 signs the plane but not the torus, and graph 2 signs both
  (parted);
- one graph alone, signing both (parted);
- neither graph signs the torus (not parted).

So mixing graphs never changes a verdict in this family.

**Owed.** A witness needs a fixture in which a face is signed under one
graph only and its partner only under another: for instance a curved
partner whose leaving direction is square to the first graph's `t`.
Build it as a unit row that m9 turns red.
