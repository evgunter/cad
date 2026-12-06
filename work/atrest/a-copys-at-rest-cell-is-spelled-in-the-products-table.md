---
id: a-copys-at-rest-cell-is-spelled-in-the-products-table
kind: issue
title: An at-rest coincidence named a copy's cell as the product spells it, though its docs say as the copy reads it; each consumer unwrapped it by hand
status: closed
opened: 2026-12-03
priority: P3
cost: E
pr: 8180
closed: 2026-12-04
---

Found by CHROME's `a-findings-face-reference-reads-as-stale` (2026-12-03).

`checks::at_rest::copy_cell` (`crates/editor-core/src/checks/at_rest.rs`) is called from `product.rs` with the product's name table. It wrote `NamedCell::Entity { input: <the copy's var>, name }`, where `name` was the product's spelling, `From { read: <the copy's var>, of: n }`. Its own doc ("the cell as that copy's placement output names it") and `NamedCell::Entity`'s ("its name in that read's table") both say the copy's own name, `n`. Its sibling sites already wrote the copy's own spelling through `keyed_by`: `site` in the component walk and `written_pair`. `copy_cell` was the one site out of line.

Each reader of the cell then had to strip the key by hand:
- `saying`'s cell map in `at_rest.rs`;
- `coincide::replay::face_of`;
- `frame::coincidence_cells` in the viewer, which did not strip it. Every face link of an at-rest finding selected the wrapped name on the copy and read as stale, "(<product node>'s payload differs)".
- `checks.rs`'s `evidence_story` said each face with the product path, "through read <tag> at Assemble <tag>".

## Closed

PR 8180. `copy_cell` keys its cell by the copy's read with `keyed_by`, so the cell carries the copy's own name. The hand strips in `saying` and `replay::face_of`, and the viewer's interim strip, are gone. Witnesses:
- `intent_s5_c_at_rest_check::a_contacts_cells_are_named_in_each_copys_own_table` (`crates/editor-core/tests/`): each cell is unique in its copy's table, and the report says no "through read";
- `offers::a_face_a_coincidence_finding_names_selects_a_resolving_face` (`crates/viewer/tests/`): each face link resolves in Properties.
