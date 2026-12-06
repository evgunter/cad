---
id: kitchen-sinks-pin-from-7938-was-blessed-without-8072s-move-and-is-pinned-unjudged
kind: issue
title: kitchen_sink's seat7/seat8 digest pin from PR 7938 was blessed on a base without PR 8072's body move, so main reads neither value; pinned at main's reading, unjudged
status: open
opened: 2026-12-05
priority: P2
cost: M
---

Filed by GREEN's `green/editor-pins` lane. A fix row for `work/green/main-red-the-seat-digests-the-memo-race-row-and-a-witness-premise-turned-after-7686.md`, which GREEN closed by pinning; the bisect is BOXFINISH's, on that row's `## Bisected`.

**What moved.** `kitchen_sink`'s digest in `editor-core`'s seat7 and seat8 committed-digest rows moved at PR 8072 (`germ/sizes-s5`, merge `f969f55879`; GERM's, `work/germ/the-seat-digests-of-four-documents-moved-at-8072-and-are-pinned-unjudged.md`), and BOXFINISH's bisect saw a second move between `fb4b905318` and `f53231530b`, to `0x1981eade2e8c0957`. `f53231530b` is PR 7938's own merge (`formwords/binders`), and its first parent already holds PR 8072. PR 7938 re-pinned `kitchen_sink` at `0x49e9cbfd747c40dd` for its own change (a family fed `fixture::digest`'s word `family`) on a branch base without PR 8072. So the "second move" is most likely PR 7938's family-feed change landing on top of PR 8072's body: each pin was taken without the other change, and main reads the two together. Not yet confirmed by a build.

**What GREEN did.** Both rows pin `kitchen_sink` at `0x1981eade2e8c0957`, main's reading at `56795a1a91` at ε default, 1e-6 and 1e-12, named unjudged in each file's `Pinned, unjudged` paragraph.

**Owed.** (1) One build at `f53231530b^1`: if `kitchen_sink` reads PR 8072's value there (not `0x1981eade2e8c0957`), the merge of PR 7938 is the second move and no other merge is involved. (2) Once GERM has said whether PR 8072's move is right, re-pin `kitchen_sink` with what PR 8072 and PR 7938 each contribute stated, or repair.

Reproduce: `cargo nextest run -p editor-core -E 'test(/^seat[78]_.*committed_digests/)'` at `f53231530b^1` and `f53231530b` (each row prints `kitchen_sink`'s digest); or the probe, `gh workflow run probe.yml --ref <ref> -f package=editor-core -f filter='test(/^(seat7_sweep_lowering|seat8_split_lowering)::/)' -f slow=true`.

Signed: (GREEN orchestrator)
