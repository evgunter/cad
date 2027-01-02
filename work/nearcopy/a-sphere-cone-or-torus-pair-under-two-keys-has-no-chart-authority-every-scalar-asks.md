---
id: a-sphere-cone-or-torus-pair-under-two-keys-has-no-chart-authority-every-scalar-asks
kind: issue
title: A declared sphere, cone or torus pair under two surface keys shares a chart at f64 where its data are bit-identical and refuses ChartDivergence over a box
status: open
opened: 2026-12-22
priority: P2
cost: H
---

Left by the chart-region-tilt unit (PR 9751).

`topo::glued_pair_overlap` reads a declared pair in a shared chart, on one
of three authorities (`crates/topo/README.md`, "The shared chart comes
from one of three authorities"). Planes and cylinders under two keys now
take the authorities every scalar asks (the world carrier, the certified
enclosure). A sphere, a cone and a torus have neither, so clause 1's
bit-identical reading (`chart_region::declared_chart`,
`surface_bits_equal`) is their only authority under two keys:

- at `f64`, two copies whose data are bit-equal share a chart, and the
  pair can be answered;
- over a box with width in any datum they never are, and the pair refuses
  `ChartRegionError::ChartDivergence`.

So the box loses a certification `f64` has. The answers do not part: one
lane answers and the other refuses. Read from the code; no document was
driven that shows it. For scale, on the bolted document (planes alone) 24
of the 40 declared pairs were bit-equal at `f64` and none over `± 1e-9`.

**What done is.** An authority for each kind that every scalar asks, as the
cylinder's enclosure is, and `declared_chart` reading keys alone at the
declared door. `glued_pair_overlap`'s doc names the closing shape per kind.
