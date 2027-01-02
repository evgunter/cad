---
id: document-scenes-thread-their-document-by-hand-beside-recording
kind: unit
title: Each document scene writes its own insert and declare helpers and threads the document, where Recording does both
status: open
opened: 2026-12-26
priority: P3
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

## `chain` is done, and reads better (2026-12-26, PR 11609)

`demos/tour/src/chain.rs` authors both its documents in one `Recording`
each. The insert and declare helpers go, `declare` and `measure` answer the
ids that they mint, and a door that reads the document mid-way
(`Placed::of`, `corner_frame`, `evaluate`) takes `rec.doc()`. Two small
helpers stay: one for a copy in the world, and `slab`, which is `prism`
answering the profile too, by whose pieces the scene names walls. The product
of several bodies is `product_of` in `world.rs`. `assembly` is not done: its documents pass between a store, edits and refusals that the
scene shows, and its authoring half was changed in place.

## Done in the first part (2026-12-26)

`impeller`, `heatsink` and `diefillet` are written through `Recording`, and so are the helpers they share in `demos/tour/src/world.rs`, each of which takes a `&mut Recording`: `prism` (an outline and its holes, swept), `seat` (a body placed on another), `on_axis` and `product_in_world` (the copy in the world, set as the product). `with_product` is `product_in_world` for a document already finished, which is what a gallery document has. `soapdish` uses the same helpers. The result reads better, and what is still awkward is on the pydoor row.

A document scene has a `build_doc` that answers a `Result`, and one function beside it that panics with the refusal's own words.

What the reading above had wrong or left out: a scene can hand its own part-way evaluation the one before it as a prior, so `served_from` is not missed. `against` does need a `Recording` form, which is `seat`: three scenes wrote its three statements out, and `plate`, `checks` and `teapot` would. It answers the space beside the copy, for a scene that repeats the copy in it.

## Done in the second part (2026-12-26)

`bracket`, `checks`, `ring`, `tubewall` and `plate` are written through `Recording`, and the galleries of `adapter` and `skinned` end on `with_product`, with their documents built by a function that answers a `Result`, as the others' are. `plate` declares its web as a variable of its own, `web`, and the assertion reads that, so nothing is read back out of the document; its `faces.remove(0)` is a pattern that says how many walls a hole has.

Left: `assembly` and `teapot`. The helpers of `world.rs` that answer a new document (`place_in_world`, `against`, `set_product`) go when the last of these has moved, and `clevis`'s gallery and the product of `springs`'s document with them. On a recording, `against` is `seat`, `place_in_world` with `set_product` of one body is `product_in_world`, and `set_product` with several bodies is `product_of`.

- 2026-12-26: `clevis.rs` is written in one `Recording`, and reads better for it: its `insert` and `eval` helpers are gone, and a sketch on a face is `rec.draw_on_face(..)` in line, where the free `draw_on_face` handed back a document to take up. It evaluates part-way twice, through `Recording::doc`. Its foot, bore and pin are `world::prism`, and the last two are seated by `world::seat`. The ear and the hub are sketched on a frame or a face, which `prism` does not take, so a local `extrude` is left for them. Its product is two bodies, which `product_in_world` does not take either, so the gallery's copy goes through `place_in_world` and `set_product`.
- 2026-12-26: a scene that edits one number of a finished document spells it out each time: `DocEdit::SetVarValue { var: VarName::from_static(name).into(), value }`, `apply`, and `.doc`. `clevis.rs` (`with_length`) and `soapdish.rs` (`with_count`) each have a helper for it. One that sets a named variable to a `FreeValue` belongs in `world.rs`.
- 2027-01-02: P3 from here. What is left is two scenes that read well enough as they are, and the document scenes that a reader copies from are done.
