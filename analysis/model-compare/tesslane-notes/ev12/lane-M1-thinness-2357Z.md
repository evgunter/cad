M1, measured: the failing window does NOT widen as the tube thins. One-rim cell, LANE_YLO −2, δ 1e9, final probe (run-wide, end lines, LANE_CLEAR_DIV, removal off). Main was run on the same cells.

End inside the division point. Least corner dot/bound per gap; the worst triangle is always on 8v1, the rim piece with the section chord:
| gap g | tube 0.1 | tube 0.01 | tube 0.001 | ×100 (tube 0.1, g×100) |
|---|---|---|---|---|
| 1e-14 | 3.457 | 3.692 | 3.716 | 3.497 |
| 1e-13 | 35.46 | 37.87 | 38.12 | 35.47 |
| 1e-12 | 355.1 | 379.2 | 381.7 | 355.1 |
| 1e-11, 1e-10 | none under 1e3 | none under 1e3 | none under 1e3 | none under 1e3 |
- All 40 runs mesh, with no fold or correction round. Main meshes them all too (108 triangles; the arm gives 140, 116, 116).
- The third-corner height scales with the tube: 0.0745, 0.00763 and 0.000765 m. The dot changes by about 7% over the 100× thinning, and in the safer direction.

End past the division point: tube 0.1 reads 4.71 / 48.3 / 481 (the lattice sliver on 5v1); tubes 0.01 and 0.001 have no triangle under 1e3.

Near the threshold at tube 0.001:
- At the 1.5×allowance piece (2.67e-15 m), the cell at c …491 refuses with UnresolvedWinding while c …493 meshes. Least dot/bound is 1.019 at both.
- 2×allowance: 1.319. 2.5×allowance: 1.498. Both mesh.
- Main meshes all of these.
- Compared with tube 0.1 (0.948, 1.227, 1.394), the thin tube reads slightly HIGHER.

Inferred: the prediction (a thinner tube puts the third corner along the rim and fails at larger gaps) does not hold on this body. The worst third corner here is the section chord point B25, and it stays well off the rim's line at every tube: the triangle's long side is about 1.36 × its height at every radius. The ratio dot/bound ≈ 0.64 × piece/allowance holds across tube, scale and gap. The case the designer describes needs a body whose third corner lies along the rim; this sweep did not produce one.

Measured: UnresolvedWinding fires even where the least dot is above 1. So the second refusal is the winding check (`[mesh.winding]`, height over longest side against the allowance) failing on that triangle, not the fold check.

Next: M2 (A), then (B).
