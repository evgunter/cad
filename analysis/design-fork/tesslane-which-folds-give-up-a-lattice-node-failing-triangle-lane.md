1(a) The failing triangle on 8v1, measured (r 0.1, c 0.7071067811865493, δ 1e9, the first attempt; LANE_DOTS_PER, nothing changed in the arm).

The triangle is B37, B25, B3.
- Resolved normal: |n| = 1.9889e-16. This is the unnormalised cross product.
- validate::normal_bound(tri) = 1.9295e-16. So |n| clears the winding bound by only 3%.
- Dot of n with the outward unit normal, per corner:
  - B37 (u −0.785398163397448279, v 90°, p (0.7071067811865474, 0.1, 0.7071067811865477)): 1.8288e-16, i.e. 0.948 × bound;
  - B25 (u −0.849433253627031259, v 45°, p (0.7071067811865493, 0.0707106781186548, 0.8040033309864500)): 1.8448e-16, i.e. 0.956 × bound;
  - B3 (u −0.785398163397445614, v 90°, p (0.7071067811865492, 0.1, 0.7071067811865458)): 1.8288e-16, i.e. 0.948 × bound.
- All three corners fail. The worst are B37 and B3, the two rim points, at 0.948.

Measured: dot/|n| = 0.92–0.93 at every corner. So the normal points outward, about 22° off the surface normal.

Inferred from those numbers: the triangle is not wound against its face. It is too small for its own normal to clear the rounding bound once projected: |n| ≈ bound, and the dot is a further 7% short. The fold check reads "folded" because dot ≤ bound, not because the triangle is reversed. That fits a fold the centre cure cannot fix: its points make more triangles of the same size against B3.

Next: 1(b), the same sweep on the ×100 cell and at another tube radius.
