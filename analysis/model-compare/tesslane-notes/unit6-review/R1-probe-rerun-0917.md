REVIEWER, PR 8613 follow-up: my differential probe re-run against `9cc85e7b822` (same source, bodies, placements and δ ladder; base a567e859fd; pre-split counter re-added to a scratch copy; release, single thread, private target). 11,382 meshes compared (both probe rounds). Note the commit sits on 6437641af6f, so it also carries main's merges since the frozen head.

**1. Rectangle faces before the split, fix against base (frozen head beside it):**
- cylinder: 0 greater / 6,024 equal / 0 fewer (frozen: same)
- cone: 0 / 3,600 / 0 (frozen: same)
- sphere: 0 / 2,849 / 61 (frozen: 24 / 2,829 / 57)
- torus: 0 / 4,097 / 175 (frozen: 18 / 4,079 / 175)
- spindle: 17 / 2,365 / 18 (frozen: 17 / 2,365 / 18)

The ceiling-edge faces are cured. Windows printed on the fix at δ 3:
- hemisphere boss (`union(block 4×4×1, ball_poled_z(0.5, (2,2,1.0)))`), face 9v5: v = (0, π/2) exactly, 8 columns, 1 row, 26 triangles = base (frozen 40).
- donut less a slab, faces 2v3 and 5v1: v = (π, 3π/2) and (−π/2, 0) exactly, 1 row each, [34, 34] = base (frozen [34, 48]).

Still greater, all 17 the thin-lemon wedges at δ 3 only, unchanged from the frozen head (this is the fold cure, not the window; the base's mesh of the f- wedge has negative signed volume):
- `rev [(0,−1) bulge 0.02, (0,1)]` Partial(2π−0.05), spindle face (3rd patch): 2 → 12, placements id, oblique, quarter turn. Window u = (−2π, −0.05), v = ±0.039995, hu = π/4, hv = 0.1149, 8 columns, 0 rows.
- same profile Partial(π+0.5): 2 → 6, three placements. Window u = (0, 3.6416), v = ±0.039995, 5 columns, 0 rows.
- same profile Partial(π), (2nd patch): 2 → 6, three placements.
- bulge 0.002, Partial(2π−0.05): 2 → 12 ×3; Partial(π+0.5): 2 → 6 ×3; Partial(π): 2 → 6 ×2 (id, quarter turn).

**2. Regressions against the frozen head: none.** Every one of the 11,382 meshes on the fix is `OK`, passes `check_mesh` and `check_winding`, has positive signed volume, and sampled deviation ≤ 1.0000 δ. No refusal, no panic, no hang. Builds refused at construction are the same set as before.

Not done: nothing but the probe (no suites, no mutants, no reading of the commit beyond its stat).
