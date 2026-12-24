---
id: main-red-seat7s-kitchen-sink-digest-moved-after-9108
kind: issue
title: main red: seat7's digest of kitchen_sink moved after 9108's pin
status: open
opened: 2026-12-24
priority: P2
cost: M
---

`seat7_sweep_lowering::the_sweep_documents_evaluate_to_their_committed_digests`
(`crates/editor-core/tests/seat7_sweep_lowering.rs:260`) fails at the
default ε on main at `3f11449ae`, run in a clean checkout:

```
kitchen_sink: 0x89ae09e093aaea85 (want 0x839c73b96345e555)
```

The other four documents hold. The pin is PR 9108's reading
(`work/boxfinish/the-seat-digests-of-four-documents-moved-at-9108-and-are-pinned-unjudged.md`).
Not bisected, so which merge moved it is not known, nor whether the move
is right. Found on `doors/author-a-sweep`, which reads the same value.
The seat8 row was not run.
