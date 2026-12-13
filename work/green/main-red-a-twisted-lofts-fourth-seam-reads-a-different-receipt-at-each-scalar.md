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
Not bisected. Not re-run on a hosted runner. Not traced. Either the
two scalars split one cell differently, which is a finding, or the
row's equality is stricter than its claim ("holds at both scalars"),
which is a re-statement.
