# design-band-extent, designer 1 — notes (MEASUREMENT/PROTOTYPE ONLY, never merge)

Base: main 2abdd9c7fa. Prototype of F1' (a closing loop's hull bounds its face on a
periodic axis the hull spans less than a turn of) in `face_extent` / `sheets`,
plus probes `TMP_EXT` (face_extent's Wraps branch) and `tmp_band_probe` (bar verdicts).

Measured (dev profile):
- Both torus faces of the bar's T ∪ P are SEAMED (seam 13v1–1v1, one edge used twice),
  `closes = true`, `loops = [None, None]`; hulls u [0, 2π], v [−π/2, π/2] (4v1) and
  v [π/2, 3π/2] (the other face): disjoint lifts, not one hull.
- With the prototype: the bar's 20 op×pose bodies at Interval are Embedded at the default ε
  and at 1e-6; at 1e-12 T ∪ P and T − P mirrored refuse Uncertified{Departure} across 15v1
  (not traced). `a_reflex_corner_on_a_cells_side::*`: only the bar's Interval pin flips;
  notched, coaxial, vertex-on-face and f64 rows unchanged. `topo --lib injective`: 639 pass.
