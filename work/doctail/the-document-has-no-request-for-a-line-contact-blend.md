---
id: the-document-has-no-request-for-a-line-contact-blend
kind: issue
title: the document and the Python door request a blend by edges only, so a line contact's band is reached only through the kernel API
status: open
opened: 2026-12-11
priority: P3
cost: M
---


Filed from BAND's `a-blend-names-a-line-contact-as-its-site`.

The kernel's blend doors take `sweep::blend::Meet`, an edge or a line contact (`topo::Contact`, a record of the operand). The doors are `fillet_edges` and `chamfer_edges` in `crates/sweep/src/blend/build.rs`. The document's blend node and the Python door still name edges only, so a user of either cannot ask for the fill between two touching pieces.

The blend's naming of what it minted at a contact is written in new rows, which editor-core's blend naming does not read yet:
- `BlendNaming::contact_bands`, `contact_trims`, `contact_arcs` and `contact_feet` (`crates/sweep/src/blend/naming.rs`);
- the source cells' fates, `contact_fates`;
- editor-core's reader is `crates/editor-core/src/names/emit_blend.rs`.

Owed:
- a persistent name for a contact in a recipe (its two cells' names);
- the projection of `Meet::Contact` through the node and the Python door;
- the naming of the new rows.
