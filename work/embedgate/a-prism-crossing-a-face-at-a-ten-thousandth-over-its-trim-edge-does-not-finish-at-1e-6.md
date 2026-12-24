---
id: a-prism-crossing-a-face-at-a-ten-thousandth-over-its-trim-edge-does-not-finish-at-1e-6
kind: issue
title: "At 1e-6 a prism crossing a face at a sine of 1e-4 half a band over its trim edge unites to a body the gate runs out of pairs on"
status: open
opened: 2026-12-23
priority: P2
cost: M
---

`topo boolean::reduce::planar_lane_rows::a_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds` is new on main (`85d01a6e88`). On the gate, since PR 10038, it passes at the default ε and at 1e-12 and is red at 1e-6. It stops at the union, at sine `1e-4`, 0.5 over.

Asked on plain main at `7f0c81b154`, ε 1e-6, `clearance::embedded` refuses the union the same way: `Budget`, 65,536 pairs, faces `3v1` and `15v1`. It answers `Embedded` for the prism, the brick and the intersection. Main finishes the union, since no gate there asks.

At this pose the face and the prism's side stay within a band of each other over about a centimetre.

**The difference is sound** (2026-12-23, main `2615128899`). An earlier text here said that it may meet itself. It is two solids that touch along a line, and the probe had handed the question both solids' faces as one. Read exactly from the stored points, they overlap by zero at sine 1e-4 and 1e-3, 0.5 and -0.5 over, at the three ε. Each solid alone is `Embedded`, the touch is recorded, and tier 3′ passes.
