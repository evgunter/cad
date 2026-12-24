---
id: a-fixture-digest-feeds-the-ordinals-of-minted-ids
kind: issue
title: fixture::digest says it feeds no mint id, but it feeds the ordinal of every id that is not a node, so an earlier mint moves every pin
status: open
opened: 2026-12-24
priority: P3
cost: E
---


Found by LATHE's document-slides lane (PR 10389).

`crates/editor-core/tests/fixture/digest.rs` says, under "What it leaves out", that **no mint id is fed**, and that "a change to how ids are minted moves no digest". `id_free` in the same file spells a node's id by its place in the evaluation order, but any other id as `@id{ordinal}`. A profile step's id is such an id, and its ordinal counts every id minted before it.

PR 10389 gave each extrude two more minted constants. Every pin of these moved, though no body, value or name did:

- `seat4_verb_lowering`, `seat7_sweep_lowering`, `seat8_split_lowering`: every document's row;
- `split_pinch_keeps::the_kite_moats_subtract_names_its_edges_where_its_result_stands`.

All but one of those suites' digest rows are in the slow set, so a PR's fast set shows only `seat4`'s empty intersect. With the ordinal left out (`@id` alone) all 16 digests read the same before and after, so the ordinals were the whole move.

**A fix:** spell a non-node id by its place too, as the count of distinct such ids met so far in the evaluation. Two ids stay apart, and a mint elsewhere moves nothing. Every pin is re-cut once. Or keep the ordinal and correct the doc.

`lib_g16_corpus_name_digests` and `m4_pr3_names_ci` read names through the same `id_free` (`fixture::digest::name_shapes`), say the same of themselves, and moved the same way.
