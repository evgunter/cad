---
id: comments-outside-the-viewer-still-name-the-feature-tree
kind: issue
title: Comments outside the viewer still name the retired feature tree as where a refusal renders
status: open
opened: 2026-12-06
priority: P4
cost: E
---


The viewer's Features pane is retired (GUI-DESIGN G6; the GRAPH unit
`graph-retire-the-features-pane`). A node's refusal is now said in
words in its status at the top of the Properties pane
(`crates/viewer/src/pane/status.rs`, `status_ui`), and the recipe
graph's box draws only a status glyph. Doc comments outside the viewer
still describe "the feature tree's fault line" or "the feature tree"
as where a refusal is drawn:

- `crates/editor-core/tests/refusal_concision_chains.rs`: the module
  header (lines 1–3), `/// A NodeErrorKind as the feature tree's fault
  line draws it` (~31), and ~477, ~1443, ~1574, ~3313, ~3471–3475,
  ~4130 and ~6792.
- `crates/editor-core/tests/refusal_concision.rs`: the header (~4),
  ~109 and ~957.
- `crates/editor-core/tests/node_standing.rs`,
  `crates/editor-core/tests/name_words_corpus.rs` and
  `crates/editor-core/src/spoken.rs` (unowned; kept here).
- `crates/topo/tests/m3_pr3_split.rs` (~1102).
- `demos/render-gui.sh` (~9), and the unowned `demos/README.md`
  (~766, ~806: "the feature tree", "a measure is a tree row reading")
  and `demos/tour/src/mcplate.rs` (~85).

The paths outside ciw's fence that have an owner are filed on their
programs: `crates/editor-core/src/product.rs` on borders
(`borders/the-empty-product-is-still-described-as-an-empty-world`) and
`crates/topo/src/boolean/refusal_routes.rs` on cleavetail
(`cleavetail/refusal-routes-names-the-retired-feature-tree`).

Find them with `rg -n -i 'feature tree|feature-tree|tree row'` over
those paths. This is wording only. The sentences the census measures
are the same ones the status draws, so what the tests assert still
holds. Only the place named is stale: "the node's status" (or "the
status line") replaces "the feature tree's fault line".

- 2026-12-24: re-banded P3 to P4: it is wording in comments, with no reader misled about behaviour.

## Merged from `refusal-routes-names-the-retired-feature-tree` (2026-12-24, tracker clean-up)

`crates/topo/src/boolean/refusal_routes.rs` ("wrapped as the feature tree's" line) is this row's now. `crates/editor-core/src/product.rs` stays with BORDERS, on `the-empty-product-is-still-described-as-an-empty-world`.
