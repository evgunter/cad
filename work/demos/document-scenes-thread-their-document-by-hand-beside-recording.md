---
id: document-scenes-thread-their-document-by-hand-beside-recording
kind: unit
title: Each document scene writes its own insert and declare helpers and threads the document, where Recording does both
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). About ten scenes write `insert`, `declare` or `edit` helpers that thread `doc = applied.doc` and unwrap the minted id: `checks`, `plate`, `bracket`, `clevis`, `ring`, `diefillet`, `tubewall`, `chain`, `heatsink`, `teapot`, `assembly`, `impeller`. `pncad::document::Recording` has `insert`, `declare`, `measure`, `apply` and `finish`, and no scene uses it. The helpers of `demos/tour/src/world.rs` would take a `&mut Recording`.

One scene first: `Recording` is described as one action of several edits, and a whole document in one may not read well. If it does not, say what is wrong on `work/pydoor/rust-document-authoring-has-no-profile-frame-or-insert-sugar.md`.

With it goes `plate.rs`, which inserts an assertion and matches it back out of the document to learn a variable's id that `Recording::declare` returns, and takes `faces.remove(0)` where it means the only face.

## A first scene written on it (2026-12-26, the `soapdish` stop)

`demos/tour/src/soapdish.rs` writes its whole document in one `Recording`, in a function that returns a `Result`, and it reads well: `declare` and `insert` answer the ids, each refusal goes up with `?`, and there is no `insert` helper. An index is declared by `declare(name, index_def(count, after))`, whose id is then the block's index, the grid's index and the yields' binder, so nothing is looked up by name. What does not fit yet:

- **The helpers of `world.rs` take and return a `Doc`**, so the scene places its copy for the gallery after `finish`. As this row says, they would take a `&mut Recording`.
- **A formula is parsed against `rec.doc().var_scope()`**, so each argument is `formula(rec.doc(), "…")?` and is bound before the call that uses `rec` mutably, where Python writes `doc.parse_formula("…")`.
- **The start is borrowed**, so a document written from nothing needs a named empty one to start from.
