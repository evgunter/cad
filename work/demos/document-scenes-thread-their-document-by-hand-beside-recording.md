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

The review of PR 11446 adds `chain.rs`, which reads `doc.output(measure, 0)` after inserting a measure where `Recording::measure` answers its outputs.

## Read 2026-12-26 (nothing run)

How `Recording` (`crates/editor-core/src/edit.rs`) would sit in a scene, by reading. `Recording::start(&doc, tol)` borrows the starting document, so a scene keeps its empty `Doc` in a binding of its own. A scene that evaluates part-way to select names (`heatsink`'s `build_doc`, for the fillet's edges) can do so without finishing: `Recording::doc` answers the document so far.
A refused edit is sticky: every later one answers the same refusal and `finish` answers it too, so a scene could use `?` or one `expect` at `finish` in place of an `expect` for each edit. The ids still come back from `insert` as a `Result`.
`Recording::served_from`, which gives a gesture an earlier evaluation, is `pub(crate)`, so a scene cannot use it; its doc says it changes no answer.
In `plate.rs`, its own `insert` and `declare` are the two helpers that go; the match on `Node::Assertion(Claim::Value { .. })` is the read-back that the row names.

## A first scene written on it (2026-12-26, the `soapdish` stop)

`demos/tour/src/soapdish.rs` writes its whole document in one `Recording`, in a function that returns a `Result`, and it reads well: `declare` and `insert` answer the ids, each refusal goes up with `?`, and there is no `insert` helper. An index is declared by `declare(name, index_def(count, after))`, whose id is then the block's index, the grid's index and the yields' binder, so nothing is looked up by name. What does not fit yet:

- **The helpers of `world.rs` take and return a `Doc`**, so the scene places its copy for the gallery after `finish`. As this row says, they would take a `&mut Recording`.
- **A formula is parsed against a scope** (`rec.doc().var_scope()`). The scene declares every variable first, takes the scope once, and closes over it, so no formula borrows `rec`. A scene that declares as it goes takes the scope again each time.

- 2026-12-26: `skinned.rs`'s `s_duct` and `adapter.rs` insert through `Recording`, and it reads well for a document of three or four nodes. The friction is on the PYDOOR row above. The scenes listed here are unchanged.

## Done in the first part (2026-12-26)

`impeller`, `heatsink` and `diefillet` are written through `Recording`, and so are the helpers they share in `demos/tour/src/world.rs`: `on_axis` takes a `&mut Recording`, `prism` and `product_in_world` are new. The result reads better, and what is still awkward is on the pydoor row.

What the reading above had wrong or left out: a scene can hand its own part-way evaluation the one before it as a prior, so `served_from` is not missed; and `against` needs no `Recording` form, since `rec.insert(Node::place(body, space, bundle))` says it, and a scene that repeats the placed body needs the space by name anyway.

Left: `bracket`, `checks`, `ring`, `tubewall`, `chain`, `assembly`, `plate` (with its assertion read-back), `teapot` and `clevis`. The helpers of `world.rs` that answer a new document (`place_in_world`, `in_world_by`, `against`, `set_product`, `replace_product`) go when their last caller has moved. Their galleries' `place_in_world` and `set_product` pair is `product_in_world`, in `soapdish` too, whose own `prism` is a copy of the shared one.
