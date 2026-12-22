---
id: blocks-on-one-floors-names-moved-only-when-two-prs-met
kind: issue
title: blocks_on_one_floor's name digest moved only when PRs 8566 and 8577 were both on main
status: open
priority: P2
cost: E
opened: 2026-12-06
---


`crates/editor-core/tests/lib_g16_corpus_name_digests.rs`'s `blocks_on_one_floor` digest was `0x8a79301884779812` and green on PR 8566 (the mate sense field) and on PR 8577 (the document sweep), each merged with the main of its day. Once both were on main it read `0xccc6bf5a6f8e2b2c` (probe run 47682128513). It was re-pinned in the main-red fix so main could go green.

The document holds rests on a floor and no sweep. Nothing in either PR alone moved it, so some interaction did: 8566's `Place` mint preimage (mates' serde form) against something 8577 changed in the mint or the slot tables. Unexplained name drift is the thing the digest exists to catch.

**Done when:**
- the cause is named;
- either the new names are argued right, or the drift is fixed;
- the dump of the document's name table before and after is attached.

A `probe.yml` run of the g16 row at 8566's merge commit on main, and at 8577's, bisects it.
