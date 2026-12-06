---
id: kitchen-sinks-digest-moved-again-after-7938-and-is-pinned-unjudged
kind: issue
title: kitchen_sink's seat7/seat8 digest moved a second time in the 32 merges after PR 7938's re-pin; pinned at main's reading, unjudged and not bisected
status: open
opened: 2026-12-05
priority: P2
cost: M
---


Filed by GREEN's `green/editor-pins` lane. A fix row for `work/green/main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686.md`, which GREEN closed by pinning; the bisect is BOXFINISH's, on that row's `## Bisected`.

**What moved.** `kitchen_sink`'s digest in `editor-core`'s seat7 and seat8 committed-digest rows moved twice after PR 7686's merge: at PR 8072 (`germ/sizes-s5`, merge `f969f55879`; GERM's, `work/germ/the-seat-digests-of-four-documents-moved-at-8072-and-are-pinned-unjudged.md`), and again at one of the 32 first-parent merges between `fb4b905318` and `f53231530b`, to `0x1981eade2e8c0957`. PR 7938 (`formwords/binders`) re-pinned `kitchen_sink` at `0x49e9cbfd747c40dd` for its own change (a family fed as `family`); that pin did not hold at its own merge, because it was blessed on a base without PR 8072's move.

**What GREEN did.** Both rows pin `kitchen_sink` at `0x1981eade2e8c0957`, main's reading at `56795a1a91` at ε default, 1e-6 and 1e-12, named unjudged in each file's `Pinned, unjudged` paragraph.

**Owed.** (1) Bisect the second move among the 32 merges of `fb4b905318..f53231530b` and say what it changed in the body. (2) Once GERM has said whether PR 8072's move is right, re-pin `kitchen_sink` with what PR 7938 and the second move each contribute stated, or repair.

Reproduce: `cargo nextest run -p editor-core -E 'test(/^seat[78]_.*committed_digests/)'` at `fb4b905318` and `f53231530b` (each row prints `kitchen_sink`'s digest); or the probe, `gh workflow run probe.yml --ref <ref> -f package=editor-core -f filter='test(/^(seat7_sweep_lowering|seat8_split_lowering)::/)' -f slow=true`.

Signed: (GREEN orchestrator)
