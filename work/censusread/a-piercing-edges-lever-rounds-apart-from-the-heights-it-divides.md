---
id: a-piercing-edges-lever-rounds-apart-from-the-heights-it-divides
kind: issue
title: The lever of a pierce is rounded apart from the two heights that it is the difference of
status: open
opened: 2026-12-29
priority: P3
cost: E
---


Found 2026-12-28 (CENSUSREAD, `spline-face-direction`).

`pierce_span` (`crates/topo/src/census.rs`) places a crossing at `r₀/ℓ`. It is
handed `r₀` and `r₁`, the two ends' heights off the plane, which `f64` reads
with one rounding (`geom::plane_offset`), and reads the lever `ℓ = r₀ − r₁`
again as `(p₀ − p₁)·n`, a longer chain. On an edge that grazes its plane the
two differ: by 3.4e-17 in a lever of 5.6e-11, on the tilted cap that
`census::pierce_tilted` pins
(`a_crossing_placed_in_a_notch_beside_it_is_the_edge_edge_passs`).

That moves the crossing along the edge by the heights' rounding over its slope,
which the function's docs allow, and no body is known that it passes wrongly:
about 6,200 blades that truly pierce were all refused.

## Done when

- The lever is the difference of the two heights that the function is handed, or
  its docs say why it is not, and the tilted caps' rows hold at the three ε.
