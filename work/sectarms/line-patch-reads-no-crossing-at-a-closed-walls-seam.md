---
id: line-patch-reads-no-crossing-at-a-closed-walls-seam
kind: issue
title: The certified line and patch walk ends at a closed wall's seam, so a line crossing within about ten bands of it refuses
status: open
opened: 2026-12-24
priority: P1
---

`crates/geom-brep/src/curve_face/line_patch.rs` proves a crossing on a
region of the chart, and grows a region over a cell's side to read one that
lies on it (`Walk::grown`). The growth is clamped to the knot domain, so at a
closed wall's seam neither side grows over it, both halve to the floor, and
the walk refuses.

Driven at band 1e-9 on the straight barrel's wall (sixteen sides, the same at
every knot), a line piercing it square on: at knots 1, 4 and 15 one crossing
in 22 visits; on the seam, and 1e-9 and 1e-8 beside it, refused; at 1e-6 and
1e-3 beside it, one crossing.

It is the limit the state walk had (`curve_face/spline_face.rs`), which reads
a closed wall across its seam in the chart's cover (`Cover`). The boolean
reads a spline face through the state walk, and no solid is known that stops
on this one.

## Done when

A region that touches a closed channel's seam is grown over it, both sides'
cells read, with the state walk's poses as rows
(`spline_face/closed_wall_rows.rs`).
