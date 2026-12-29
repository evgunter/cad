---
id: a-shallow-tray-with-a-round-edge-does-not-open-square
kind: issue
title: A tray between one and two walls deep with a round edge does not open square, where its hollow meets the end across from it
status: open
opened: 2026-12-29
priority: P2
---


## What

A tray `h` deep, with one edge of its mouth rounded, opened at the top with a
wall of `t`. The end along the round goes straight down from the flat's edge
by `t`, so it reaches `t` in, and the floor's inner side stands `h - t` below
the top. Where `t < h < 2t` the two pass each other: the end would run into
the floor's wall, and the hollow beside the round is cut off below it.

`shell_open` refuses `OpeningShallow`, which says how deep the body is there
and what the walls need. `a_shallow_tray_with_a_round_edge_refuses`
(`crates/sweep/tests/shell_square_ends.rs`) pins it on a tray 6 by 4 by 0.35
with a round of 0.25 and a wall of 0.2. Flat ends refuse the same tray, since
the opened face runs smoothly into the round.

## Owed

The body that the definition gives there: the part of the end above the
floor's inner side, joined to the floor's wall where the two meet. The mouth
is cut from the hollow as though every end were clear of the wall across from
it (`clear`, `crates/topo/src/shell/square.rs`), so the cut has to read where
an end meets that wall, and stop there.
