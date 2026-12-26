---
id: a-fitted-faces-volume-is-its-area-pass-at-seconds-a-reading
kind: issue
title: A fitted face's volume still takes seconds, and for an offset's fit most of it is the area pass's midpoints
status: open
opened: 2026-12-24
priority: P2
cost: M
---


(CANAL implementer, `canal/fitted-volume`.)

## What

The rectangle lanes read a spline face at a fixed grid a knot-span
rectangle, so a face costs its spans. A fit has hundreds. What is left of
its volume, now that no reading pays for the whole net, is that grid, and
mostly the area's: `area_midpoint_taylor`
(`crates/geom-brep/src/props/quad/area.rs`) at `AREA_CELLS_PER_SPAN` = 32
each way.

## Measured

Release, a 4-core cloud container, one run each.

- **An offset's fit**, bicubic, 75 × 7 control points, 288 span
  rectangles: 3.0 s a reading. The area pass is 82% of it, and 66% is
  `Certification::between`, the de Boor step at the area's midpoints. The
  exact flux rule is 15%.
- **A blend's fit** (`fit_blend_spec` on `canal/band-fit`: a fillet
  between two crossing cylinders, cubic along, one rational quadratic
  across) takes the rational lane, at 38 ms a span: round 0 alone is
  1.2 s at 35 × 3 points (ε 1e-6), and 7.3 s and 9.7 s at 180 × 3 and
  257 × 3 (ε 1e-9). The area is about three quarters of it: the midpoints
  42%, and the pads of its hull blocks (`MeasureCells::area_bounds`) 30%.
  The flux hulls (`MeasureCells::block_hulls`) are 18%.
- The same blends as chamfers are polynomial, and cost 0.05 to 0.06 s and
  0.28 to 0.37 s.

**The fillet's flux is no narrower for its spans.** Round 0 encloses it
to 4.1e-10 m³ at 35 points along and to 3.8e-10 at 257, since the width
that is left is the one span's across the band. A round halves the cells
both ways all the same.

## Owed

A cheaper area cell or a higher-order area rule, as
`the-area-pass-at-32-cells-a-span-halves-a-one-span-faces-resolution`
asks for a one-span face, at an enclosure no wider than today's. The grid
itself is a decision (O6, `crates/geom-brep/README.md`). A fit with fewer
knots costs less by as much
(`work/encl/an-offset-fit-keeps-every-knot-it-refined-to.md`).

## Since `quad/area-refines` (2026-12-26)

The grid of a first reading is what it was, so this stands. Two things to
build on: a cell's pad is half what it was (`cell_mean_reach`), so 16 cells a
span would read about as wide as 32 did; and the first reading need not be
narrow any more, since a question that waits on the area refines it
(`props/quad/area_blocks.rs`). A coarser first reading is then the cheap way
out, at the price of a wider `area_pad` beside a volume that did not need it.
