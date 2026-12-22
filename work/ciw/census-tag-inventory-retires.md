---
id: census-tag-inventory-retires
kind: unit
title: TAG_INVENTORY and SHARED_TAG_WORDS are retired; a one-concept word is one const
status: closed
opened: 2026-12-11
priority: P4
cost: E
refs: [8965]
closed: 2026-12-11
---

Ev approved on PR 8965 (Q3, 2026-12-11). Delete `TAG_INVENTORY` and `SHARED_TAG_WORDS` from `crates/pncad-py/src/tests.rs`; tests that need a word roster read it from the maps in `src/tags.rs`. A word two maps share as one concept is one const both maps read — which ones is `work/census/sixty-one-tag-words-…`'s question, not this row's. No coincidence marker. Typed `Literal[...]` returns in `pncad.pyi` are a separate product question, not part of this row.

## Closed

`TAG_INVENTORY`, `SHARED_TAG_WORDS`, `TAG_CONSTS` and the two tests comparing against them are deleted from `crates/pncad-py/src/tests.rs`; the slot and validation-refusal rosters are read off `src/tags.rs` by `read_tag_table`.
