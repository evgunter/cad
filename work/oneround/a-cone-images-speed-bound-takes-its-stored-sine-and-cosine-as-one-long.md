---
id: a-cone-images-speed-bound-takes-its-stored-sine-and-cosine-as-one-long
kind: issue
title: A cone image's bound on the speed of v takes its stored sine and cosine as exactly one long
status: open
opened: 2026-12-30
priority: P3
cost: E
---


`projected_speeds` (`crates/geom-brep/src/pcurve_cache/speed.rs`) bounds a
cone image's `|v′|` by the carrier's own speed `|C′|`: `levers_read` gives the
cone's second channel no lever. The image writes `v` along its stored
`(sin α, cos α)`, so the bound is `|C′|` times that pair's length, which
rounding can leave about `1e-16` above one. The bound is then short by that
share of itself.

Found by HONEONE's lane while it landed PR 12332, by reading. No image was
found whose speed passes the bound, and nothing was measured.

## Done when

The bound charges the length of the stored pair, or a comment beside it says
where that rounding is already held.
