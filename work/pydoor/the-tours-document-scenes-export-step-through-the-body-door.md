---
id: the-tours-document-scenes-export-step-through-the-body-door
kind: issue
title: The tour's document scenes leave as STEP through the body writer, never through the document's export door
status: open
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
