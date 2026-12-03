---
id: main-red-the-near-flat-off-grid-cone-cuts-far-interval-leg-reads-embedded-at-1e-12-against-its-departure-pin
kind: issue
title: At ε = 1e-12 the near-flat off-grid cone cut's far Interval leg reads Embedded against its pin of Departure, independent of past-corner's floor
status: open
opened: 2026-12-03
priority: P0
cost: E
---

## Finding

Found by `embedchart/nodes-union-repin` on 2026-12-03. The finding was
not traced, and the leg is not re-pinned.

Run as `CAD_TOLERANCE_EPS=1e-12` on main `14f4777fc` (dev profile, opt-level 1):
`self_intersection_proves_injectivity::a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`
panics in `twin_class`: "((1.9, 0.47, 0.11), (0.052, 0.031, 0.0), true),
Out at Interval, ε = 1e-12, is pinned Departure: Embedded". That is
`BASE_CUT_NEAR_FLAT_OFF_GRID`'s far pose. It is the leg
`work/pcert/an-interval-base-cut-of-a-cone-does-not-build-at-1e-12.md`
records as refusing "on two planes".

**It is not past-corner's floor.** The same body reads `Embedded` with
the ellipse piece walk off (`TMP_NOWALK` on
`embedchart/nodes-union-repin-measure`, the probe
`tmp_cone_beside_wrap` with `TMP_PSI=0.0`). It reads `Embedded` at
default ε and at `1e-6` too, where the row pins it so.

Owed: find the merge that moved it, and trace whether this `Embedded`
is a true certificate before the `Fine` pin moves to `Embedded`. A
pinned refusal that turns `Embedded` is not re-pinned on the move alone.
