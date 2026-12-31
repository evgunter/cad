---
id: main-red-a-level-cut-of-a-tube-across-its-walls-seam-builds-where-its-row-pins-a-refusal
kind: issue
title: Main red: a level cut of a closed spline tube builds where its slow row pins the refusal Unpaired
status: open
opened: 2026-12-30
---


`a_face_across_its_walls_seam_at_rest::a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name`
(topo's slow set, `crates/topo/tests/a_face_across_its_walls_seam_at_rest.rs:261`)
is red on main `831cb8dc2bc`, at the default ε, with "cut at 0 and 0.5: None":
`topo::split` of the tube by the plane `z = 0.3` returns a result, where the
row expects `SplitReduceError::WallSection` with `WallSectionFault::Unpaired`.
The row stops at its first tube, so the second, whose seam lies inside a face
(0.4 and 0.95), is not read.

The likely cause, not bisected, is PR 12075, which joins a section where it
crosses a closed spline wall's seam. What the split builds was not looked at.
PR 11652 (open) lists such a section as one ring, and meets the same row.

## Done when

The two pieces of each tube are shown right, by their volumes against a second
path, and the row holds them; or the split refuses by name again. The *Not
yet* of `crates/topo/src/splitting/wall_runs.rs` on a loop about such a wall
says what is then so.
