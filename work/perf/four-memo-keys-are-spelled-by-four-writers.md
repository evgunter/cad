---
id: four-memo-keys-are-spelled-by-four-writers
kind: issue
title: Four memo keys are spelled by four writers
status: open
opened: 2026-12-23
priority: P2
cost: M
---

`geom_brep::memo::Words` (PR 9824) writes a memo's key as words, each list
behind its length and each variant behind its tag, and limb 2's three memos
use it. Three more are written by hand:

- `geom-brep/src/patch_bound.rs`, `chart_key` (`chart_sups` and `offset_meters`' memos read it);
- `geom-brep/src/carrier_net.rs`, `basis_key`;
- `mesh/src/memo.rs`, `KeyWriter` (bytes, not words, and another crate).

No two inputs were found to share a key under any of them. The cost is that
each is checked by its own reader, and PR 9824's review found that a key can
leave out a stored number the reading uses (a frame's third axis)
with no row red. What is wanted is one writer, and one row that walks every number a
key must hold. Found by PR 9824's review. The stores
beside the keys are `the-process-wide-memo-store-is-written-by-hand-three-times`.
