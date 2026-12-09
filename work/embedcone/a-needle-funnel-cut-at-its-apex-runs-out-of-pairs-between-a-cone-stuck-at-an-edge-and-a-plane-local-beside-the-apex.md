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
