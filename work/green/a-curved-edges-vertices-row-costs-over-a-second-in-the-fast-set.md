---
id: a-curved-edges-vertices-row-costs-over-a-second-in-the-fast-set
kind: issue
title: topo loop_winding::turn_rows::a_curved_edge_is_joined_to_its_vertices costs over a second in the fast set, and the kernel job's cost bar reds on it
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P2
cost: C
---


`loop_winding::turn_rows::a_curved_edge_is_joined_to_its_vertices`
(`crates/topo/src/loop_winding/turn_rows.rs:926`, new on main in
`afbc0d04e9`, 2026-12-24) took 1.087 s in the hosted `test (kernel)` job
of PR 9599 at `3e014188e0`, against the job's bar of 1.0 s for one test.
Every test in that run passed, and the job is red on the time alone. PR
9599 does not touch the file. It has not been timed on main alone.

The fix is a cheaper row, or its line in the slow set's filter
(`.config/nextest.toml`, `docs/prompts/ci-and-merging.md` for the rule).

Closed: the row is two. The fast one reads the loop one way round at `f64`, at
each of `EPS`; `a_curved_edge_is_joined_to_its_vertices_every_way_round` is
every way of `answers`, on the slow list.
