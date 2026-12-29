---
id: a-cubic-edged-prisms-union-is-refused-at-a-vertex-with-pr-10438s-reading
kind: issue
title: With PR 10438's reading, a prism whose straight edges are cubic nets is embedded and its unions are still refused
status: open
opened: 2026-12-29
priority: P2
---

## Finding

PR 10438 reads an edge on its two surfaces, which is what the gate lacks for a prism whose long edges are straight and stored as cubic nets (`two-planes-meeting-at-a-straight-edge-stated-as-a-cubic-net-are-not-parted`). On its head 9dd9ff839e2 the bodies of `a_cubic_prism_crossing_a_face_half_a_band_over_its_trim_edge_builds` (`crates/topo/src/boolean/planar_lane_rows.rs`), at a sine of 1e-3 and the trim edge half a band over and half a band under, answer `clearance::embedded` so, at 65,536 pairs:

| Body, cubic edges | 1e-9 and 1.37e-12 | 1e-6 |
|---|---|---|
| the prism | embedded, 1.6 to 2.2 s | refused `Departure` at `Edge(7v1)`, faces `1v1` and `3v1`, 187 and 205 s |
| the union | refused `Departure` at `Vertex(7v1)`, 43 to 75 s | refused on the pair budget, 113 and 181 s |
| the difference, two solids | embedded, up to 34 s | over: one embedded, one refused on the pair budget, 387 s; under: not reached |
| the intersection | embedded | over: embedded; under: not reached |

The union's pair is `3v1` and `9v5` with the trim edge over, `3v1` and `15v1` with it under. With line edges each of these bodies is embedded at every ε, in under 0.1 s.

Main builds these bodies, since no gate there asks the question. At the gate they would refuse.

The limits: opt 1, one machine; the facts are the fixture's (`Geometric::fixture`) and not a finish's; the run at 1e-6 was stopped at 25 minutes. Nothing was run on the gate with PR 10438 in it.

## Not known

Which corner at the vertex is unread. The pair was not traced. PR 10438 has a later head that reads a corner once more in the finest cell; the prism at 1e-6 was not asked there.

## Next

Trace the union's pair at 1e-9: what each face is presented as at the vertex, and whether a cubic edge beside a line at a vertex shared alone is a shape already under way.
