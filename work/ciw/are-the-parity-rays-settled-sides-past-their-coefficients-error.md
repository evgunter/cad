---
id: are-the-parity-rays-settled-sides-past-their-coefficients-error
kind: issue
title: LinePatchRead::Winding settles a side of its parity ray at margins just past Kε (13,639 flagged on the lily); is each past the error of the coefficient it was read from?
status: open
priority: P2
opened: 2026-12-27
---

## What

`row_parity` (`crates/geom-brep/src/curve_face/line_patch.rs:1264`) reads a
boundary row by the sides of its Bernstein coefficients.
A wrong side here gives a wrong parity, so a crossing counted or missed wrongly, so the margins must be larger than what the
coefficient itself may be wrong by. They are read past the band (Kε), and
the band is not derived from that error.

The smallest settled margins in the sweep of 2026-12-27 (run 52098371843),
all on `demo/lily`:

| ε | Kε | least settled margin |
|---|---|---|
| 1e-6 | 1e-5 | 1.0454e-5 |
| 1e-9 | 1e-8 | 1.00027e-8 |
| 1.37e-12 | 1.37e-11 | 1.4637e-11 |

## What would answer it

A bound on the error of one coefficient: the cut's net, the halvings down
to the region, and the products with the line's frame. For scale only, one
`f64` rounding of a number near 0.1 is about 1e-17, far below every margin
above; how it grows through the halvings is not derived, and that is this
row. A rough count, not a bound: 80 halvings that each add two roundings of a
number near 1 come to about 2e-14, some 800 times below the least margin
above. It leaves out the weights, the frame's products and the patch's own
size, none of which has been read. If a settled margin lies below the bound, the answer may be wrong and
this is P1.

Found by CIW, reading
`work/instr/refinement-walks-flag-rules-2-and-3-by-construction-in-the-gated-sweep.md`.
Not started.
