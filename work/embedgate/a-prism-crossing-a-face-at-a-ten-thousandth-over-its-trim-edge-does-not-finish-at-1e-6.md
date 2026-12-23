---
id: a-prism-crossing-a-face-at-a-ten-thousandth-over-its-trim-edge-does-not-finish-at-1e-6
kind: issue
title: At 1e-6 a prism crossing a face at a sine of 1e-4 half a band over its trim edge unites to a body the gate runs out of pairs on, and its difference is read as meeting itself
status: open
opened: 2026-12-23
priority: P2
cost: M
---

`topo boolean::reduce::planar_lane_rows::a_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds` is new on main (`85d01a6e88`). On the gate, since PR 10038, it passes at the default ε and at 1e-12 and is red at 1e-6. It stops at the union, at sine `1e-4`, 0.5 over.

Asked on plain main at `7f0c81b154`, ε 1e-6: `clearance::embedded` of the two operands and the three results, all their faces, at the default depth and 65,536 pairs. Main finishes all five, since no gate there asks.

| body | answer |
|---|---|
| the prism, the brick, the intersection | `Embedded` |
| the union | `Budget`, 65,536 pairs, faces `3v1` and `15v1`: the refusal that the gate gives |
| the difference | `Crosses`, a coincidence of faces `1v1` and `3v1` at the charts' `(0.015, -0.0667)` and `(0.02, 0.3)`, 1.7e-16 apart |

At this pose the face and the prism's side stay within a band of each other over about a centimetre.

## Not known

- **Whether the difference truly meets itself.** If it does, main builds a body that crosses itself here, and that is the boolean's to answer. If the two stations are one point that the faces share, the witness is wrong. Settle this one first.
- What the gate says of the difference: the test stops at the union.
