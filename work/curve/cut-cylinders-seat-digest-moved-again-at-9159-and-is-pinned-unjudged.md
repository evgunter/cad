---
id: cut-cylinders-seat-digest-moved-again-at-9159-and-is-pinned-unjudged
kind: issue
title: cut_cylinder's seat7/seat8 digest moved again at PR 9159 (conic/anchor) and nobody has judged the body; it is pinned at main's reading
status: open
opened: 2026-12-15
priority: P2
cost: E
---


Filed by PICKUP, closing GREEN's `main-red-the-seat4-seat7-seat8-digest-pins-at-fb9d787aa` by pinning.

**What moved.** `cut_cylinder`'s digest in `editor-core`'s seat7 and seat8 rows (slow set) moved from `0x885fc121a1fda815` to `0xcb267475659ea4fa` at **PR 9159** (`conic/anchor`, merge `93632ed84`). Hosted probes at the default ε: the merge before it (#9277's, `e696001d90d`) reads `0x885f…`, and 9159's merge reads `0xcb26…`. Its earlier move, at PR 9108, is BOXFINISH's `the-seat-digests-of-four-documents-moved-at-9108-and-are-pinned-unjudged`.

**Related.** PR 9159 also parts `cut_cylinder`'s revalue apart-move at a period mark, which reads exactly 0.0 at its anchor (`work/conic/cut-cylinders-apart-move-parts-at-a-period-mark-exactly-zero-at-its-anchor-since-9159.md`). The same change in where the conic reads its anchor may be what moved the body.

**Owed.** Say what PR 9159 changed in `cut_cylinder`'s body and whether the new body is right. If right, re-cut the constants in `seat7_sweep_lowering.rs` and `seat8_split_lowering.rs` with that sentence, and strike this row from their `Pinned, unjudged` paragraphs. If wrong, fix the evaluation.
