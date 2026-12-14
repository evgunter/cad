---
id: two-walks-to-a-root-are-spelled-by-hand-beside-lineage-minted
kind: issue
title: Two walks to a lineage root are spelled by hand (material's hops, zip's Roots::find) beside lineage::Minted::root
status: open
opened: 2026-12-07
priority: P3
cost: E
---

Filed by `heldrecords/spell-parting` (PR 8687) at its review, which
replaced its own two such loops with `crate::lineage::Minted::root`.

## What

Two walks to a lineage root are written by hand:

- `crates/topo/src/boolean/material.rs` `images` (the `Cell::Edge` arm's
  `while let Some(&up) = self.hops.get(&at)`), over `hops`, a
  `BTreeMap<EdgeKey, EdgeKey>`;
- `crates/topo/src/boolean/zip.rs` `Roots::find`, a union-find root
  without path compression.

`crate::lineage::Minted` holds such rows with the freshness check that
makes the walk terminate (`Minted::push`) and walks them
(`Minted::root`); `Substitutions::survivor` and `chase` do the same for
substitution rows.

## Owed

Each held in the lineage type whose rows it is, or a sentence at the
site saying why it is not one (a union of classes, as `Roots` may be,
is not a mint list).
