---
id: the-seat-digests-of-die-chamfer-and-cut-cylinder-moved-at-9006-and-are-pinned-unjudged
kind: issue
title: die_chamfer's seat4 digest and cut_cylinder's seat7/seat8 digest moved at PR 9006 (squaring-cross-form) and nobody has judged the bodies; they are pinned at main's reading
status: open
opened: 2026-12-15
priority: P2
cost: E
---


Filed by PICKUP, while it re-pinned the seat digests for GREEN's `main-red-the-seat4-seat7-seat8-digest-pins-at-fb9d787aa`.

**What moved.** These `editor-core` digest rows are in the slow set, and PR 9006's diff names neither of them, so they did not run on its PR. At **PR 9006** (`oneround/squaring-cross-form`, merge `1750091ffea`):
- `die_chamfer` (seat4) moved from `0xbacc688c54ffb021` to `0x6b52775fff3ca461`. It was judged before this.
- `cut_cylinder` (seat7 and seat8) moved from `0xcb267475659ea4fa` to `0xf03da07d3174c8c9`.

Hosted probes at the default ε: the merge before it on the first-parent line (`ea2412c2cad`) reads the old values, and 9006's merge reads the new ones. The other seat documents read the same at both merges.

**Not only the signed zero.** PR 9006 writes a zero component of a squared seam as `+0` where the old form could write `−0`. A probe that folded `−0.0` to `+0.0` inside `fixture::digest` still read different digests at the two merges (`die_chamfer` `0xc561…` vs `0x2bde…`, `cut_cylinder` `0xddb0…` vs `0x2023…`). So the bodies carry a real change in value. That fits the PR's own statement that it changes the last bits of every frame minted by squaring at `f64`.

**Owed.** Say whether each new body is the old one moved by the frame's last bits and nothing else, for example by comparing the two bodies' vertices and frames at the two merges. If so, re-cut the constants in `seat4_verb_lowering.rs`, `seat7_sweep_lowering.rs` and `seat8_split_lowering.rs` with that sentence, and strike this row from their `Pinned, unjudged` paragraphs. If not, find what else moved.
