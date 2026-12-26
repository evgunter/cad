---
id: a-document-cannot-hold-an-imported-body
kind: issue
title: A document cannot hold an imported body, so no verb reaches one from a document or from Python
status: open
opened: 2026-12-24
priority: P1
cost: H
design: true
refs: [step-import-discards-the-entity-ids-that-are-its-identity-channel]
---

Found by the review of PR 10322 (a draft as a document node).

`import_step` (`crates/step-import/src/lib.rs`) hands back a body at the
kernel seat, and no `Node` variant (`crates/editor-core/src/node.rs`)
defines one: a document's bodies are those that its own recipe builds.
Python imports a file as a value (`py/value.rs`) and has no edit that puts
it in a `Doc`. So every verb that a document reaches (fillet, shell,
split, draft) is out of an imported part's reach, though the kernel door
under each takes it.

`docs/DRAFT-DESIGN.md` (DR2) gives drafting an imported body as one of the
two uses that the verb is for, and marks this as *Not yet*.

**Open.** What the node reads and stores (the file, its digest, the
adopted body), what its content key is, and how its entities are named so
that a selection survives a re-import. The file's entity ids are the
candidate for the last, and the import drops them today
(`step-import-discards-the-entity-ids-that-are-its-identity-channel`).

**Done when** a STEP part stands in a document as a body variable, its
faces can be selected, one verb is run on it, and it saves, loads and
replays.

- 2026-12-26 — **What a scene does without it**, from the tour's
  `bearingplate` stop (`demos/tour/src/bearingplate.rs`), which fits a plate
  to an imported bracket. Every kernel door that it tried holds on the
  imported body. What it lacks is all the document's: it finds the bracket's
  flange by its shape, since no face has a name and the selectors read a
  document (`Flange::read`); it asks its clearance of the engine's sweep, and
  not as an assertion; its sizes are numbers copied out of the bracket, so
  another bracket changes the plate only by a new run; and Python can import
  the bracket and measure it whole, and neither read a face nor drill it.
