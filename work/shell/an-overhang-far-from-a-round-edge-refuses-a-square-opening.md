---
id: an-overhang-far-from-a-round-edge-refuses-a-square-opening
kind: issue
title: Beside a round edge the whole opened face is moved in, so an overhang far from the round refuses a square opening
status: open
opened: 2026-12-30
priority: P1
---

## What

Where a wall runs smoothly into the opened face, the hollow with that face where
it stands does not exist, and the hollow is offset with the whole opened face as
deep as the walls' ends go. What stands across from the face far from any end
is then in the way. `shell_open` refuses `NoSquareEnd` with `Deep`, although the
body is there to be had.

`an_overhang_far_from_the_end_is_in_the_way_of_the_depth`
(`crates/sweep/tests/shell_square_ends_near_a_wall.rs`) pins it on a bar with a
round of 0.5 at one side of its top and an overhang 0.35 thick at the other,
2.5 away, with a wall of 0.2.

## Owed

Move in only the part of the opened face that the end needs, or cut the hollow's
mouth without moving the face (`first_to_stand`, `crates/topo/src/shell.rs`).
