---
id: the-edge-curve-view-gate-cannot-see-a-whole-arena-read-of-the-curves
kind: issue
title: The edge-curve view gate greps get_curve_geom( and .curves.get( / .curves[, so a whole-arena read of the curves (&body.curves, .curves.iter()) passes it unseen
status: open
opened: 2026-12-12
---


## Finding

`live::tests::production_reads_an_edges_curve_only_through_the_view` (`crates/topo/src/live.rs`) looks for three needles: `get_curve_geom(`, `.curves.get(`, `.curves[`. A read of the whole arena, such as `&body.curves` handed to a function or `body.curves.iter()`, matches none of them.

Witness: `topo::copy_out::copied_out` (`crates/topo/src/copy_out.rs`, branch `boxfinish/body-scalar-map`) reads `&body.curves` raw. It rebuilds the arena slot for slot, every key at its version (`rekeyed`), and refuses a curve no edge names (`CopyOutError::OrphanCurve`). No per-edge view offers either, so it cannot go through the view. The gate passed it without listing it.

What to decide: widen the needles to every read of the field (`.curves` not followed by an identifier character), or parse field reads (`source-scope`), and list whole-arena readers by name with their reason.
