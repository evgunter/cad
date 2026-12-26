---
id: a-drilled-rod-at-25-degrees-refuses-a-vertex-disagreement-with-no-seam-sliding
kind: issue
title: A cross-drilled rod shelled at one seam pose refuses a vertex disagreement, with no seam sliding
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
branch: shell/drilled-rod-vertex
---

A review of PR 10381 found it. Rod R 10 mm less a through hole of radius
1.5 mm crossing at 25°, both seams at 0, shelled by 2.5 mm: the offset
door refuses `VertexDisagreement`, 4.7 mm, though no seam slides past
anything. At two other seam poses the same body shells
(`crates/topo/src/replace_face.rs`).

It was a false refusal, and wider than one pose: with the seams at 0, every
rod drilled at 25° refused, at a wall of 0.5 mm too, and so did a 1.5 mm hole
at 35° and at 45° under 2.5 mm. Three readings were off, each its own cause.

- **The section stopped before its corner.** The ball that the moved edge's
  section is read over was sized by the slide at the old edge's middle. A loop
  at a shallow crossing is long and thin, and its tips slide farther, so a
  corner at a tip landed past the ball. The section is now read again over a
  ball that holds the corners (`replace_face::past_its_reading`).
- **The corner went to the hole's other side.** The rod's seam crosses the
  widened hole twice, and the old corner stood nearer the wrong crossing, so
  the Newton from it ran there. The corner now keeps the crossing of its own
  sense, into the wall or out of it (`offset_derive::kept_root`).
- **The corner was named a turn off.** The old end stood between the widened
  loop's two sides, its foot fell on the wrong one, and the edge then read as
  running backward (`MovedCornersPass`). The arc between two corners is now the
  one that holds the old edge's middle and none of the loop's other arcs
  (`replace_face::on_its_turn`).

Rows: `shell_pipe_tee::{a_hole_whose_tips_outrun_the_edges_middle_shells,
a_corner_nearer_the_holes_far_side_keeps_its_own,
a_thin_hole_widened_at_a_slant_shells}`, and
`two_seams_that_pass_on_a_slanted_loop_refuse` for the pass that is real.

The first and the third are mended in part. What still refuses with no seam
passing, 30.6° under 2.5 mm among it, is
`work/shell/a-thin-loop-whose-corners-keep-their-order-refuses-as-if-they-passed.md`.
