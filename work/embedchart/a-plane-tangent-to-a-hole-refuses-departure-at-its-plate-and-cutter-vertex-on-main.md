---
id: a-plane-tangent-to-a-hole-refuses-departure-at-its-plate-and-cutter-vertex-on-main
kind: issue
title: A plane tangent to a hole refuses Uncertified Departure at the plate and cutter's shared vertex, as built, on main
status: open
opened: 2026-12-06
priority: P1
cost: M
---


## Finding

Found by `embedchart/cylinder-window-strip`, which was asked to check it
on clean main. Run on `origin/main` at `c7fa0a7c5` (dev profile, a
fresh worktree), and the same on that unit's branch:

`sweep::all wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op`
fails in `band_open_mixed_chain::embedded_in_every_pose`
(`crates/sweep/tests/band_open_mixed_chain.rs`, its `assert!`, line 682
then):

```
plate ∪ cutter, as built: Refused(Uncertified { a: FaceKey(1v1), b: FaceKey(2v3),
shared: Vertex(VertexKey(11v1)), arm: Departure })
CellReceipt { candidates: 44, discharged: 13, violated: 0, within: 0, refused: 1,
splits: 0, outside: 0, certified: 0, by_kind: 13, abandoned: 30 }
```

It refuses at depth 0 (`splits: 0`), as built, at `f64`. The test is in
the slow set (`.config/nextest.toml`), so no PR gate runs it unless a
diff names it; the nightly does. The rows that last held it
(`work/embedcorner/a-plane-cell-holding-an-arc-and-a-line-across-a-thin-face-reads-local.md`,
`a-plane-corner-where-a-line-runs-on-tangent-into-an-arc-reads-no-leaving.md`)
are closed.

Not traced: which merge turned it red, and the pair's presentations.
