---
id: a-copys-at-rest-cell-is-spelled-in-the-products-table
kind: issue
title: An at-rest coincidence names a copy's cell as the product spells it, though its docs say as the copy reads it; each consumer unwraps it by hand
status: open
opened: 2026-12-03
priority: P3
cost: E
---


Found by CHROME's `a-findings-face-reference-reads-as-stale` (2026-12-03).

`checks::at_rest::copy_cell` (`crates/editor-core/src/checks/at_rest.rs`), called from `crates/editor-core/src/product.rs` with the product's name table, writes `NamedCell::Entity { input: <the copy's var>, name }`. Here `name` is the product's spelling, `From { read: <the copy's var>, of: n }`. Its doc says "the cell as that copy's placement output names it", and `NamedCell::Entity`'s doc (`crates/editor-core/src/coincide.rs`) says "its name in that read's table". The copy's table holds `n`, not the wrapped name.

Every consumer that reads the cell in the copy has to unwrap the key by hand:
- `coincide::replay::face_of` documents the convention ("A product `⊔`'s name of the read's entity, keyed by that read, is the read's own name there") and strips it.
- `frame::coincidence_cells` (`crates/viewer/src/frame.rs`) did not strip it. It selected the wrapped name on the copy, so every face link of an at-rest finding read in Properties as "no longer resolves … (<product node>'s payload differs)". CHROME now strips it there too.

Decide which side is wrong: the cell is spelled as the copy reads it (then both unwraps go away), or the docs state the product spelling and the unwrap gets one home beside `NamedCell`. Witness: `offers::a_face_a_coincidence_finding_names_selects_a_resolving_face` (`crates/viewer/tests/offers.rs`).
