---
id: a-drives-store-and-a-documents-could-be-one
kind: issue
title: A drive's store of results and a document's could be one
status: open
opened: 2026-12-25
priority: P3
---

Found by the review of PR 10917 (2026-12-25). A drive keeps its results in one
store (`crates/editor-core/src/eval/store.rs`) and a document's runs in another
(`crates/editor-core/src/eval/kept.rs`). `crates/editor-core/README.md`
("Results that outlive a run") gives three differences, and none of them needs
a second store:

- **a drive's key holds the box.** That is what `serves` asks here of a
  clearance, beside the keys;
- **it drops nothing until the drive ends.** That is a rule of what stays with
  no limit;
- **its leaves never wait for each other.** A store that nobody contends never
  answers that one should.

What does differ is where a refusal is kept and the type of a claim
(`KeepsIn::Store` and `KeepsIn::Kept`, `crates/editor-core/src/eval/mod.rs`).

**Repair shape.** One store, whose owner says what stays and whether an asker
may wait.
