---
id: main-red-a-plane-across-a-wall-closed-on-itself-pairs-its-section-and-refuses-at-the-merge
kind: issue
title: main red: topo's a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name now pairs the section and refuses at the merge
status: open
opened: 2026-12-29
priority: P2
cost: E
---


`crates/topo/tests/a_face_across_its_walls_seam_at_rest.rs`
`a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name` (slow
set, ε = 1e-9) wants the section refused as `WallSectionFault::Unpaired`.
On main at `e577db2b494` the section is paired and the split goes on to
the merge, which refuses:

```
cut at 0 and 0.5: Some(Finish(Merge { side: Above, error: KeptBoundaryUndecided { face: FaceKey(3v1), edge: EdgeKey(7v1), escalation: MustCarryEscalation { rung: Arm, .. margin: MarginDiag(Invalid) .. station: Some(1) } } }))
```

It passed at `b51fe53e965`, so a change between the two moved it; which one
is not searched. Two things to settle: whether the split is now meant to
build there, which would retire the row's name, and why the merge reads an
arm that is no number at a station of a kept edge.

```
cargo nextest run --ignore-default-filter -p topo --test all \
  -E 'test(/a_plane_across_a_wall_closed_on_itself/)'
```
