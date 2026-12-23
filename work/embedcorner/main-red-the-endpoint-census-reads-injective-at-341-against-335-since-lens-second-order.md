---
id: main-red-the-endpoint-census-reads-injective-at-341-against-335-since-lens-second-order
kind: issue
title: main red: certified_endpoint_census reads topo injective.rs at (341, 117) where the roster pins (335, 117), since PR 8188
status: closed
opened: 2026-12-09
priority: P1
cost: E
branch: embedcorner/census-injective-341
closed: 2026-12-09
---



## Finding

Filed by EMBEDSMOOTH (`embedsmooth/lift-corners`, PR 8821), which edits
the census file and so runs it. `geom-core::all
certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`, the assert near
line 1221) reads `("crates/topo/src/injective.rs", 341, 117)` where
`ROSTER`'s `injective.rs` row pins `(335, 117)`.

Attributed by running the census binary against each first-parent main
merge's `crates/topo/src/injective.rs`, the rest of the tree held fixed:
335 at `f3b261ec85` (PR 8782) and every merge before it back to
`eb3ce4a2f6`, 341 at `06ad98a850`, the merge of PR 8188
(`embedcorner/lens-second-order`), and since. So 8188 added six reads,
none of which asks `is_certified()` (the asking count stays 117). Its
gate did not select the census, a slow test in a file it did not edit
(CIW's `tree-wide-source-censuses-in-the-slow-set-run-on-no-pr-that-moves-a-site`).

The same run reads `clearance.rs` two over its pin, which is filed on
EMBEDWALK as
`main-red-the-endpoint-census-reads-clearance-at-73-against-71-since-thin-torus`.

## Fix

Find the six reads 8188 added in `injective.rs`. Ask `is_certified()` at
each, or argue each safe at its site. Then move the row to 341 and add
those reads to the row's prose.

## Closed

The six reads are `lens_leaves`' and `lens_graph`'s reads of the lens
curve's lifted span ends (two each) and `lens_runs`' two run ends, each
a piece cut from that span. All six are parameter reads, safe by the
roster's class (2): `clearance`'s `boundary_of` admits a face only where
every lifted value certifies. No ask was added; the row is re-pinned at
`(341, 117)` with the six in class (2)'s prose.
