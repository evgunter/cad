1(b) The sweep g = 1.8–4e-15 m (scaled ×100 on the ×100 cell), inside and past, δ 1e9, final probe (run-wide, end lines, LANE_CLEAR_DIV, removal off). Three bodies: r 0.1 ×1, r 0.1 ×100, r 0.05 ×1.

Measured:
- Realised rim piece. f64 rounding of c puts each cell into a few discrete pieces: none (merged), 1.49–1.50×allowance, 1.99–2.00×allowance and 2.49–2.50×allowance. The multiples are the same on all three bodies. The allowance is 8ε·|p|: 1.785e-15 m (r 0.1), 1.785e-13 m (×100), 1.779e-15 m (r 0.05).
- At 1.49–1.50×allowance, every body refuses, on face 8v1. Two outcomes:
  - UnresolvedWinding, no fold round: r 0.1 ×1 at g 2.2e-15 in; ×100 at g 2e-13 and 2.2e-13 in; r 0.05 at g 2.2e-15 in (5v1 and 8v1).
  - Triangulation after 3 or 5 fold rounds: g 2.5 and 3 (×1e-15, or ×1e-13 on ×100) in, on all three bodies.
  - The least first-attempt dot/bound at this piece: 0.948 (r 0.1 ×1), 0.928 (×100), 0.975 (r 0.05).
- 1.99–2.00×allowance: meshes. Least dot/bound 1.227 (r 0.1), 1.213 (×100), 1.272 (r 0.05).
- 2.49–2.50×allowance: meshes. Least dot/bound 1.394, 1.427, 1.446.
- Past cells: no rim piece. The lattice sliver (division column against end-line column) gives least dot/bound 1.259 (r 0.1, 2.43e-15 m), 1.300 (×100) and 0.975 (r 0.05). At r 0.05 the past cells at g 2.2–3e-15 take ONE fold round on 5v1 and then mesh.
- So 1(c) is measured: yes, the lattice sliver can fail the same way. At r 0.05 it reads below 1 and costs a fold round; it did not refuse in this sweep.
- Third-corner height above the short side, worst triangle: 0.0745 m (r 0.1), 7.45 m (×100), 0.038 m (r 0.05).

Measured conclusion: the failing window sits at the same multiple of the allowance on every body (1.49–1.50× refuses, 2× meshes at about 1.2). It does not move with scale. Halving the tube (third-corner height 0.0745 → 0.038 m) moves the dot by only about 3% (0.948 → 0.975).

Inferred: dot/bound ≈ (piece/allowance) × (a geometric factor of about 0.63–0.65). The height cancels, because |n| = short × height and normal_bound = allowance × longest side, and longest ≈ height here. That fits a window that is a fixed multiple of the allowance, as long as the third corner stands well off the rim. M1 tests the thin-tube case where it does not.

New since the last report: UnresolvedWinding is a second refusal mode at the same piece (the triangulation rejects the triangle's winding before any fold round).

Next: M1 (tubes 0.1, 0.01, 0.001; g 1e-14 to 1e-10, both sides), then M2 (A) first.
