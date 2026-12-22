---
id: the-tours-document-scenes-export-step-through-the-body-door
kind: issue
title: The tour's document scenes leave as STEP through the body writer, never through the document's export door
status: closed
closed: 2026-12-21
branch: pydoor/tour-scenes-document-step
pr: 9740
opened: 2026-12-10
priority: P1
cost: M
---


The tour writes every scene's STEP in one place
(`demos/tour/src/lib.rs:700`ff): it finishes the scene's kernel body
(`topo::finish`) and hands it to `pncad::step_export::step_string`.
That is the right door for a body built through the kernel verbs. For
a scene that is a recipe document, the library has a door in the
document's own vocabulary, and no demo calls it:

- `pncad::export::step_for_node` (`crates/pncad/src/export.rs:185`):
  one node's value from an `Evaluation`;
- `pncad::export::export_document_step` (`:309`): the whole
  document's product, a `⊔`'s pieces each its own solids (a family's
  members, a split's two halves).

Its module doc says the door exists because the one-shot journey
("build a bracket, export STEP") stopped at "measure" without it. The
tour's document scenes (`bracket`, `plate`, `heatsink`, `impeller`,
`teapot`, `assembly`, …) still take that longer road: evaluate, pull
the body out, finish it, write it.

**What would close it.** The document scenes export through
`export_document_step` (or `step_for_node` where a scene exports one
node), and the body writer stays for the scenes that are not
documents. If the two lanes' files differ for the same body, that is a
finding to file, not something to smooth over. A scene whose product
the document door refuses is gap-commented with its refusal.

## Closed

The tour's document scenes write their STEP through the document's
door. A scene body that is a node's value says so
(`SceneBody::of_node`, `demos/tour/src/lib.rs`), and its file is
`pncad::export::step_for_node`'s: `bracket`, `diefillet`, `diepips`,
`diecomposed`, the teapot's vessel and lid, `impeller6/8/12`,
`heatsink5/7/9`, `clevis`. The assembly's bodies are its documents'
products (`SceneBody::of_product`), so
`bench`, `bench60`, `bench90` and `benchlayout` are
`export_document_step`'s. The sealed teapot's round trip exports through
`step_for_node` too (`node_step`, `read_back`). Kernel-verb scenes keep
the body writer. No document scene is refused by the door.

`run_body` pins it: for a document body it also writes the body through
`step_export::step_string` and asserts the two files are the same bytes,
in every tour walk (CI's eps 1e-12 walk; the nightly's default, 1e-6
and 1e-12 walks). This pins what a scene shows against what its door
exports, not the writer itself: both sides end in the same
`step_string`. Every node scene matched first time. The assembly's four did
not: the scene had read `product_recorded(..).body`, which is in the
gather's frame, so the three swings rendered and exported one pose. The
scene now composes the product into the world
(`pncad::export::product_body_in_space`), the files match, and the bench
renders move (the PR's `[render]` commit). The library half, that
`product` and `product_named` hand out a frame-less body, is
`work/borders/product-named-hands-back-a-body-in-a-frame-it-does-not-name.md`.

Sweep (`step_string`/`step_round_trip` in `demos/`, then every scene
body built beside an `evaluate`, then every product body read without a
composition): the PR body lists the hits and their dispositions.
