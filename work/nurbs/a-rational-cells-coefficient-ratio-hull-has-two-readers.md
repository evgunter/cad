---
id: a-rational-cells-coefficient-ratio-hull-has-two-readers
kind: issue
title: The hull of a rational cell's first-order coefficient ratios a_k/b_k is read twice, by geom's quotient_slopes and by SSI's CellNet, with no shared home in geom_core
status: open
opened: 2026-12-10
priority: P4
cost: E
---


## Finding

Filed by EMBEDWALK for NURBS (PR 8913's review, 2026-12-10). Two
readers form a rational cell's first-order quotients over the knot
cell, cut them to a sub-rectangle, and hull the ratios `a_k/b_k` into
a box:

- `geom`'s `quotient_slopes` and `quotient_pieces`
  (`crates/geom/src/surfaces/nurbs.rs`, behind `NurbsSurface::rect_jet`);
- `geom-brep`'s SSI `CellNet` (`crates/geom-brep/src/ssi/enclose.rs`:
  `of_spans`, `cut`, `ratios`, `derivative_box`).

`geom_core::spline::QuotientPiece::coordinate_range` is a third
spelling of the per-coordinate hull, which neither reader calls. The
two readers differ in the frame they read the block in (a cell middle
against the block's first point) and in how a refusal is guarded
(`certainly_positive` on the denominators against none). Both are
sound.

## Owed

One home in `geom_core::spline::derivative` for a cut block's
`S_u`/`S_v` box (a `CellFirstQuotients` method, say), read by both;
or the reason the two need different readings.
