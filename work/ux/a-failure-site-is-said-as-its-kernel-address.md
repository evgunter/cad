---
id: a-failure-site-is-said-as-its-kernel-address
kind: issue
title: a failure's site line says the face by its kernel address, where it should be an entity mention a click selects
status: open
opened: 2026-12-13
priority: P2
cost: M
refs: [a-failure-reads-in-kernel-vocabulary]
---


## Finding

PR 9168's review (should-fix 4): the Properties *where:* line under a
failed fillet reads "at the side wall over piece 1 of loop 0 step 0 of
Extrude 1" (`docs/gui-shots/2026-12-13/02-fillet-60mm-after.png`).
`a-failure-reads-in-kernel-vocabulary`'s design says a site is an
entity mention: a named face, edge, vertex or profile step, said as the
editor shows it, which a click selects.

The fix pass says the line within the run's name tables
(`tree::site_lines` now speaks through `Speaker::of(doc).within(evaluation)`),
the shortest form that tells the minter's names apart, but that is
still the name's words, not a mention.

## What it needs

`editor_core::spoken::Mentioned` holds a node or a variable
(`crates/editor-core/src/spoken/sentence.rs`, `enum Mentioned`). A site
mention needs a third arm, a stable name with the node and body it is
read on, spelled by the editor's own words for the entity ("the end
face of Extrude 1"), and `crate::relations::link`
(`crates/viewer/src/relations.rs`) answering it with the face, edge or
vertex selection. The spelling of an entity in a person's words is
naming work the `names` module's owners hold (`work.py territory
--files -` on `crates/editor-core/src/names/`), so the vocabulary is
theirs to agree.

## Read 2026-12-26 (nothing run)

- `site_lines` is in `crates/viewer/src/nodes.rs` now, and still makes a
  sentence and no entity mention.
- `relations::link` takes the document alone and answers from node and variable
  ids. An entity arm likely needs the evaluation as well, to find the drawn
  body and the name in it, so its signature and callers change too.
- What a click would select is partly at hand: `SiteSaid::unlit` already says,
  from `marks::SiteMark`, when a named entry lights nothing in the picture.
