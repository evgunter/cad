---
id: main-red-a-curved-edge-joined-to-its-vertices-costs-a-second
kind: issue
title: Main red: a turn row costs 1.03 to 1.08 s in the fast set
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: E
---

`topo loop_winding::turn_rows::a_curved_edge_is_joined_to_its_vertices`
(`crates/topo/src/loop_winding/turn_rows.rs:926`) is over the 1 s bar of any
fast-set test, so `test (kernel)` is red on PRs that run it, after all their
tests pass. Two hosted runs of 2026-12-24, neither PR touching the file:

| PR | job | cost at the median runner | fastest alone | runner |
|---|---|---|---|---|
| 10398 | 159491845944 | 1.033 s | 0.806 s | 0.780x the median |
| 10648 | its `test (kernel)` on `8e1bfcea5e` | 1.082 s | 1.326 s | 1.225x the median |

It came with PR 10435, merged 2026-12-24 14:04Z. The row reads one loop of
twelve arcs and a spike at each of `EPS`, every way `answers` turns it. Fewer
of those ways in the fast set and all of them on the slow list would do. Which
of them guards what is SCALAR's to say.

Closed: the row is two. The fast one reads the loop one way round at `f64`, at
each of `EPS`; `a_curved_edge_is_joined_to_its_vertices_every_way_round` is
every way of `answers`, on the slow list.
