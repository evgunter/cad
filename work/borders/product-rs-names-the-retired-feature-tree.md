---
id: product-rs-names-the-retired-feature-tree
kind: issue
title: product.rs doc comments name the retired feature tree as where a node's state is drawn
status: closed
opened: 2026-12-06
priority: P3
cost: E
closed: 2026-12-24
---


The viewer's feature tree is retired (GUI-DESIGN G6; PR 8538): a node's
state is drawn as its recipe graph box's status glyph and said in its
status at the top of Properties (`crates/viewer/src/pane/status.rs`).
`crates/editor-core/src/product.rs:391` still says "per state the
feature tree draws that node in". This is wording only: "per state the
node's status draws it in". Split from
`ciw/comments-outside-the-viewer-still-name-the-feature-tree`, because
the path is on borders' ground (`work.py territory`).

## Closed (2026-12-24, tracker clean-up): merged into `the-empty-product-is-still-described-as-an-empty-world`

One lane does both in one change, and `the-empty-product-is-still-described-as-an-empty-world` now carries what is left of this row.
