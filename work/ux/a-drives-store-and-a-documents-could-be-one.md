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

## Read 2026-12-26 (nothing run)

Are the three differences all of them? Two more turned up in the code, and
both are rules of an owner rather than of a key:
- the document's store counts versions of one node (`AT_ONCE`, two) and tells a
  third to wait (`Working::OnOthers`, `eval/kept.rs`). A drive's leaves ask for
  many versions of one node at once, one a box. That is the third difference
  seen from the other side: "may not wait" has to switch this count off too, as
  `RunOf::Trial` already does.
- a drive's leaf that finds a slot claimed works the result out itself and
  does not publish it, and in a debug build it is compared with the holder's
  (`Duplicate`, `eval/store.rs`).
So `RunOf::Trial` is likely the nearest thing the document's store has to a
drive's leaf: not counted, and held by a handle (`Stay`) until its owner lets go.
