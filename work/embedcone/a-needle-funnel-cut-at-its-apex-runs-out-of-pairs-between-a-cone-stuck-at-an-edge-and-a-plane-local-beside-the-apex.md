---
id: a-needle-funnel-cut-at-its-apex-runs-out-of-pairs-between-a-cone-stuck-at-an-edge-and-a-plane-local-beside-the-apex
kind: issue
title: A needle funnel cut at its apex runs out of cell pairs: its cone stuck at an edge against the cut plane read Local within 2e-7 of the apex
status: open
opened: 2026-12-08
priority: P1
cost: M
---


## Finding

From `embedcone/apex-remeasure` (2026-12-08), re-measuring
`a-cone-cell-near-two-shared-rulings-at-a-tiny-end-reads-local-at-zero-ofs-last-arm`
on main `40a4c3e886` with the verdict door asked of every finished body
and printed (`origin/embedcone/apex-remeasure-measure`,
`measure/embedcone-apex/a2.sum`, hosted `probe.yml` run `48229118607`).

`mesh::all reach_probes::a_needle_funnel_cut_at_its_apex_meshes_at_every_delta`
(that row's fifth sighting, then `…_refuses_typed`) no longer reaches
`zero_of`. Of its 20 asks, 16 are `Embedded` and 4 (one per δ, the same
body) refuse `Budget { stop: Pairs { max_cell_pairs: 65536 }, a: 1v3, b: 5v1 }`
at 39,908 discharged / 1 refused / 65,531 splits, 44 s each, f64:

- the last pair, depth 29, across edge `6v3`, apex vertex `4v3` in reach;
- cone `1v3`, cell `u ∈ (5.396928, 5.397311)`, `v ∈ (9.94e-6, 4.05e-5)`,
  presented `Structural(Edge(2))` (`present`'s stuck reading of its edge
  2, not `zero_of`);
- plane `5v1`, cell `u ∈ (−2.1e-7, 2.1e-7)`, `v ∈ (−2.0e-7, 2.0e-7)`,
  presented `Local`, and not at `zero_of` (the ask's `zero_of` `Local`
  count is 0).

The plane's cell is within `2e-7` of the apex in its chart and still
`Local`; the cone's is `1e-5` from it and stuck at an edge. Neither the
cone/cone pair nor the exit the old row traced.

**Unchecked:** which of `present_plane`'s `Local` exits the plane takes;
which edge `Edge(2)` is (a ruling or the cut's section edge); whether a
smaller cell would change either (the walk ran out of pairs at depth 29,
not out of depth). The test passes on main: the gate is not asked there.

## Count

1 test, 1 body at 4 δ, f64. Cost to run: about 190 s at CI's build.

## Measured on main (2026-12-09, the budget re-measure)

This is evidence from `embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`'s `## Measured (2026-12-09)`. The harness is main `47fbdfc848` with a log-and-pass gate ask: each finished solid that holds no record asks `clearance::embedded` at depth 40 and 65,536 pairs. It lives on `embedwalk/budget-remeasure-instrument`, which is not for merge. Each test below has at least one body refusing on the budget. Each is routed here by its family and by the refusing pair's shape (shared edges, shared vertices, nearest vertex distance); none is traced pair by pair.

These are this row's two funnel bodies. They still refuse `Budget(Pairs)` Cone/Plane in `mesh`.

- `mesh` `reach_probes::a_needle_funnel_cut_at_its_apex_meshes_at_every_delta`: Pairs Cone/Plane
- `mesh` `reach_probes::the_unit_funnel_cut_near_its_apex_meshes_at_every_delta`: Pairs Cone/Plane

## Not moved by a split's named axis (2026-12-10, PR 8901)

On the apex lane's measure tree with the named axis (run 48529624042), the
body's four asks still refuse `Budget(Pairs)` at 274,352 splits in all, the
same as before (48529327363). None of its splits took a named axis: its
`Local` is not `zero_of`'s.


## Not moved by a rate-named axis (2026-12-10, embedcone/rate-axis, a candidate not merged)

On main's tree with the gate harness (before 48558087217, after
48565835657 and 48569035844), the needle funnel's four asks still refuse
`Budget(Pairs)` Cone/Plane at 273,760 splits in all, identical before
and after, and the unit funnel's six at 502,074; no split of either took
a named axis (`named=0`). Traced (run 48566189666, every
`Unpresented::Local(None)` counted by line): of each refusing ask's
131,293 `Local` exits, 131,182 are `graph` in `present_curved_as` —
`graph_read` reads the curve as a graph over neither column axis in the
cone's cell — and 81 and 30 two others. The cone is never presented, so
no departure is read and no rate straddles.
