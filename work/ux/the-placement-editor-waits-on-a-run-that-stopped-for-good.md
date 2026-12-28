---
id: the-placement-editor-waits-on-a-run-that-stopped-for-good
kind: issue
title: The placement editor holds a change until the picture answers the document, which a run out of its member budget never gives
status: open
opened: 2026-12-24
---

Found driving PR 10479's scene. In a document whose run runs out of its
member budget, open a copy's placement editor and choose "a new space".
The panel says "pending, not in the document: the change waits for the
picture to answer the document: the copy is drawn where it would stand",
and the change is never offered: the run has stopped, and no picture is on
its way until a count is lowered. Everything that the edit reads has
settled, and the session takes the same edit when it is asked directly
(`crates/viewer/tests/review_10479.rs`).

The cause is `self.session.busy()` in `crates/viewer/src/pane/create.rs`
(the placement tool's "Each change is offered as it is made"), which is
true of a run that stopped as it is of one still going. A draft is derived
against the landed pair, and what it needs of that pair is the nodes that
it reads. Ev's rule in PR 10449 is that each answer appears as soon as what
it reads is worked out, so the editor should ask whether those nodes
stand as the committed document has them, and not whether the whole run
has landed. That is the per-node state that the store of results
(`work/doctail/evaluation-has-no-resident-cache.md`) gives the viewer.
