---
id: a-thin-strips-slope-is-read-on-a-square-grid
kind: issue
title: The slope across a thin strip beside a wall's side is read on a square grid of sub-windows
status: closed
opened: 2026-12-27
closed: 2026-12-27
priority: P2
cost: E
---

The boundary pass reads the wall's slope against a curved partner over strips
beside each side (`Partner::partial`, `crates/geom-brep/src/ssi/boundary.rs`),
on 8 by 8 sub-windows whatever the strip's shape. A strip is thin, down to
10⁻⁴ of the wall and less, so seven of the eight cuts across it read the same
again. On one lofted wall for a half turn (PR 10996), where a side is read in
parts, that was 6.9 of the 15.4 thousand million instructions of a ball joined
under a rim.

The pieces across are as few as the strip is thin (`partial_grid`), and the
square grid is read after them where they give the slope no sign.
