---
id: a-plane-tangent-to-a-hole-refuses-departure-at-its-plate-and-cutter-vertex-on-main
kind: issue
title: A plane tangent to a hole refuses Uncertified Departure at the plate and cutter's shared vertex, as built, on main
status: closed
closed: 2026-12-06
pr: 8469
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

## Closed by `embedchart/plane-tangent-main-red` (PR 8469, 2026-12-06)

Turned red by PR 8129 (first-parent bisect between the nightly heads
`2d018a067` and `98189aee3`). The pair is the plate's top, `z = 1`,
`Structural` at the tangent vertex (its line runs on tangent into the
hole's arc), and the cutter's wall, `x = 1`, whose two shared lines meet
there at a straight angle. `unsigned_against` typed the wall stuck
against the unpresented top, so `departure`'s both-stuck return refused
at depth 0. Left to split, the wall is presented from depth 7 with the
shared line as a side, which the top's carrier signs.

`unsigned_against` now leaves only a straight angle of two walls straight
in the chart (`straight_through`): two lines at an angle, and every corner
holding an arc, stay typed. Rows: `wedge_end_doors`'s pinned test, the
union off the grid at both scalars and in every pose, the union whichever
side, hole and tilt, and topo's
`two_shared_lines_through_a_vertex_are_not_stuck_against_an_unpresented_partner`.
