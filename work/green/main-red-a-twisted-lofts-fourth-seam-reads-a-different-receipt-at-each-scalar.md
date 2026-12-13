---
id: main-red-a-twisted-lofts-fourth-seam-reads-a-different-receipt-at-each-scalar
kind: issue
title: main red: self_intersection_proves_injectivity::a_twisted_loft_holds_along_its_seams_at_both_scalars reads the fourth seam's receipt 95 discharged at Interval and 92 at f64
status: open
opened: 2026-12-13
priority: P2
cost: E
---


## Finding

Found by EMBED's `embed/widths-as-signs` while measuring sweep's
embedding modules (slow set, default ε, test profile at opt 1, this
box). `crates/sweep/tests/self_intersection_proves_injectivity.rs:6785`,
`a_twisted_loft_holds_along_its_seams_at_both_scalars`, fails
identically on main `312fad6da9` and on that branch's merged head
`fd9ebc138a`:

```text
assertion `left == right` failed: every seam reads one receipt at both scalars
```

Every seam holds at both scalars. Three of the four seams read one
receipt. The fourth reads `discharged: 95, splits: 94` at `Interval`
(left) and `discharged: 92, splits: 91` at `f64` (right), at the same
depth 19 and `certified: 19`. The row asserts the receipts are equal,
so a scalar-dependent split count turns it red without any verdict
moving.

The row was last green when filed by
`work/clear/departure-graph-separator-weighs-each-heading-by-its-cells-offset-along-the-edge.md`.

## Cause (traced by `embed/no-run-gate`)

The fourth seam's two receipts part at main `7adcfa85a9`, where
`spline_plane` (`crates/topo/src/injective.rs`) offers a spline edge's
plane at `f64` only. With that separator offered at `f64` alone, the
seam splits further at `Interval`. It holds at both scalars on the same
certified count (19), with `f64` discharging fewer cells (92 against 95).
`work/embedsmooth/a-spline-meridian-coplanar-only-to-rounding-gets-no-plane.md`
(P2, open) is the same plane missing at `Interval`.

## Fix

PR 8537 (`embed/no-run-gate`) restates the row. Both scalars must hold
with one certified count, and the receipt at `f64` must discharge no
more than at `Interval`. The row then pins what the seam's certificate
claims rather than the split count of one separator's offer.
