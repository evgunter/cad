---
id: a-meet-of-a-flipped-plane-reverses-its-direction-uncounted
kind: issue
title: A Meet of a flipped plane reverses its axis, and a sensed side's walk does not count it
status: closed
opened: 2026-12-06
closed: 2026-12-25
priority: P3
cost: E
---


`PoseDef::Meet { a, b }` is the axis two planes meet in, along `a`'s
normal crossed with `b`'s (`crates/editor-core/src/pose.rs:333`,
evaluated at `crates/editor-core/src/eval/wire/pose.rs:534`). A flip of
either plane reverses that cross product, so `Meet(Flip a, b)` is
`Meet(a, b)` reversed. The walk a sensed mate's side is admitted by
(`crates/editor-core/src/mate/value.rs`, `odd_flips`, through
`PoseDef::kept`) stops at a `Meet`, which keeps no pose, so an axis mate
whose side reads `Meet(Flip a, b)` is admitted reading its own sense
reversed, and the spin's `flipped` does not undo that flip either.

Found in the dual review of PR 8566 (the mate holds its sense). The
designers' ruling on that PR counts a frame's flip read through a role
that it reverses; a `Meet` is the one other construction whose
direction a flip beneath it reverses, and it was left for this row.

The fix: the walk reads a `Meet`'s two planes as both kept, counting
the flips of each (the cross product reverses once per reversed plane),
and the spin's `flipped` agrees. A row pins `Meet(Flip a, b)` and
`Meet(a, Flip b)` refusing `Reversed` on a sensed axis side, and
`Meet(Flip a, Flip b)` admitted.

## Closed

2026-12-25, PR 11087. `Meet` is retired into the line of a plane cut by a
plane, and the walk (`PoseDef::sensed_through`) reads both planes of it, so a
flip of either is counted and two cancel. The row is
`a_sensed_mate_refuses_a_cut_exactly_where_its_flips_reverse_what_it_reads`
(`crates/editor-core/tests/a_cut_makes_a_finer_pose.rs`), which also covers
the frame through an axis, whose flip was not counted either.
