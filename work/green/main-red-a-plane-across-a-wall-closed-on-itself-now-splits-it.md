---
id: main-red-a-plane-across-a-wall-closed-on-itself-now-splits-it
kind: issue
title: Main red (slow set): a plane across a wall closed on itself splits it, where the row pins a refusal by name
status: open
opened: 2026-12-30
priority: P2
cost: E
---

`topo::all a_face_across_its_walls_seam_at_rest::a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name`
(`crates/topo/tests/a_face_across_its_walls_seam_at_rest.rs:261`, slow set) fails at the
default ε with "cut at 0 and 0.5: None". It asks that `topo::split` of a closed tube by
the plane `z = 0.3` refuse as `WallSectionFault::Unpaired`, and the split now succeeds.

Found by the local slow run of PR 12314 on `a4f819af3ec`. With main's
`crates/topo/src/boolean/ops.rs` of `3ca0793435f` put back, the only source file that the
PR changes, it fails in the same words. Which merge made the split build is not looked into.

P2, and not lower, until the two halves are checked: the row is there because an arc could
be paired wrongly across the wall's seam, so a split that succeeds may be right or may be a
wrong body.

## Done when

The halves are held to their closed form. If they are right, the row asks for them, for both
of its tubes. If they are not, the split refuses again, and this row is a P0.
