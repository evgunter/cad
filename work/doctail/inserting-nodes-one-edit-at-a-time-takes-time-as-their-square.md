---
id: inserting-nodes-one-edit-at-a-time-takes-time-as-their-square
kind: issue
title: Inserting N nodes one edit at a time takes time as N squared: 53 s at 3,000 instances
status: open
opened: 2026-12-24
---

Measured by `probes/thread-scale` on `newverbs/thread-scale-probe`
(2026-12-24, 4 cores, release, debug assertions off): putting 3,000
instances of one part in a document, one `DocEdit::InsertNode` at a time,
takes 53 s, about 18 ms an edit.

**Likely cause**, from reading the code and not profiled: `door`
(`crates/editor-core/src/edit.rs`), the frame of every edit, clones the
document and then holds the whole of the result to each backstop
(`unread_anonymous_vars`, `yields_door`, `space_faults`, `indices_faults`,
`reversed_sides` over both the old document and the new, and the reads
after them). So one edit costs time in proportion to the document,
whatever it writes, and N inserts cost N². Which of these dominates is
the first thing to measure.

Found beside `work/perf/an-assemblys-peak-memory-grows-with-the-square-of-its-instances.md`.
