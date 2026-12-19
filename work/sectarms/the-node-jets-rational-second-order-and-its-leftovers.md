---
id: the-node-jets-rational-second-order-and-its-leftovers
kind: issue
title: The node jet's rational second order costs fifty times ders, and stage 2 left three parallel readings
status: open
opened: 2026-12-14
priority: P2
cost: M
---

Found by PR 9282's delta re-review (stage 2 of
`the-sweep-visits-every-cell-of-a-nearly-osculating-nodes-disc`), which
passed it to merge with these as follow-ups.

## Cost

`NurbsBoxes::jet` at `JetOrder::Second` on a rational wall assembles the
second order from the cell's homogeneous nets by the quotient rule over
the raised nets. Measured per call (test profile, 2000 windows):

| wall | `ders` | Point | First | Second |
|---|---|---|---|---|
| rational p=2 q=4 | 0.11 ms | 0.17 ms | 1.6 ms | 6.8 ms |
| rational p=2 q=2 | 0.06 ms | 0.08 ms | 0.72 ms | 3.1 ms |
| polynomial p=2 q=4 | 0.10 ms | 0.12 ms | 0.29 ms | 0.50 ms |

The cheaper reading, the quotient rule over native nets as
`geom::rect_jet` does, is wider and was not taken.

Since PR 9313 every window a chart's slope is read over against a curved
partner pays this read (`ChartPhi::partial`, `ChartPhi::about_middle`):
each sweep cell the sweep reads for regularity, each side-pass strip and
each one-arc window. PR 9313's review measured it per cell: the read
about the middle adds about 13 % to `regular` on a polynomial wall
(1.1–1.8 ms against 8–14 ms for the first-order reading), and about
100 % on a rational one (10–17 ms against 9–15 ms), so `regular` roughly
doubles on a rational wall. The one committed sweep row on a rational
wall, `curved::rows::a_side_lying_on_the_sphere_is_a_side_region`
(`standing`, weight `1/√2`), reads 3 times over 1 cell, so no row measures that
cost. The unit: commit a rational row through the sweep with a real
cell count, then weigh the native-net reading against it.

## Untested path

`certify.rs` `node_ends` (around 3261-3272) no longer refuses a wall with
an inexact scalar; it reads the jet over `wall.boxes()` at any `T`. Sound
by argument and by the reviewer's fuzz (8.93M comparisons, 0 misses), but
`node_end_rows` runs at `f64` only. Add a row with a bracketed wall.

## Leftovers

- `node.rs:155` `hessian_over` reads `whole` at Second and discards it
  when `splits > 1`: one full read in 65 at `NODE_BOX_SPLITS = 8`.
- `derivative.rs:1948` `cut_over` shares a denominator by convention;
  `QuotientPiece::new` checks only the count, not the bidegree.
- Two first-partial readings over a closed rectangle in `NurbsBoxes`:
  `deriv_box_closed` (`enclose.rs:1526`, `meets`) and `jet(.., First)`
  (`enclose.rs:1609`, `span_range` plus a closed cut). Look at
  `deriv_hull` and `speed_sup` too.
- `critical::at_crossing` (`critical.rs:180`) repeats `along_line`'s
  value half and takes a concrete `NurbsBoxes<f64>`, bypassing
  `node::jet`.
- The relation to `rect_jet` and `rect_box` is written only in PR
  9282's body; `point_over`'s doc (`enclose.rs:1683`) names neither.
- `mixed_weight_patch` (`enclose.rs:5087`) says its first cells are
  polynomial but nothing asserts `CellPointNet::polynomial()`.
- `derivative.rs:1813-1819` states measurements (0.74 vs 1.55, 10⁻¹⁴,
  twentyfold) with no row beside them.
- `QuotientPiece`'s doc (`derivative.rs:287`) omits `cut_first` from its
  builders.
- `work/boxfinish/a-validity-check-an-arm-choice-and-an-off-log-check-stop-at-the-values-non-answer.md:46`
  lists `exact_certified`, which PR 9282 deleted; that site is
  discharged.
