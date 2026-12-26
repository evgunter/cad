---
id: a-run-of-joins-on-carriers-can-end-several-zeros-off-a-vertex-it-took
kind: issue
title: A run of joins read on carriers can end several zeros off a vertex that it took, since each join reads the edges as the last one left them
status: open
opened: 2026-12-26
priority: P2
cost: M
design: true
refs: [a-join-of-two-edges-on-two-near-parallel-planes-takes-back-a-real-corner]
---

Found by the review of PR 11488, 2026-12-26. It is on main too.

**What happens.** Where a pair does not fix two edges' locus, the join reads each edge on the other's carrier, over its whole length (`one_carrier`, `crates/topo/src/boolean/edge_join.rs`). `join_all` then joins vertex after vertex, and each reading is of the two edges as the last join left them. Nothing reads the vertices that earlier joins of the run took. So each join can be within the band, and the edge that is left not be.

**Measured.** A chord between two records of one plane, as a bow whose vertices are joined from the middle out, one end and then the other, each a further half of the run away and 0.15 zeros off the line as it stands. The worst vertex taken ends 5.5 zeros off the edge that is left at eps 1e-9, 7.6 at 1.37e-12, and 3.1 at 1e-6.

Pinned by `boolean::edge_join::pair_carrier::a_run_joined_outward_by_turns_ends_zeros_off_a_vertex_it_took` (topo), which names this row. The test chooses the order of the joins. `join_all` takes them in the vertices' arena order, and no door is known to make such a bow.

**The design question.** DESIGN `[verdicts.closeness]` says that however many acts one operation runs, each reads the cells and descriptions that its operands handed it, and never what an earlier act of it left. Read so, a join would hold the edge it makes against every vertex that the run has taken. Tier 3 asks the same predicate of a finished body, which does not know those vertices: it would call joinable a vertex that the run rightly left, and refuse the body. So the two would have to part, or the run be decided whole before its first join.
