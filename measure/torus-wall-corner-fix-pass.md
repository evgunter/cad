# torus-wall-corner fix pass: census door and tour walk (MEASUREMENT ONLY, never merges)

- Tree: `embedchart/torus-wall-corner` at `e7642d3501` plus `TMP_GATE` (clearance.rs, validate.rs) from
  `embedchart/remeasure-main-a`, adapted to main's `embedded(&Geometric, faces, band, budgets)` (the gate
  reads `topo::geometric` at `Tol::witness()`), and the body rows' file at the lane's fix.
- Before: the same tree with `injective.rs` at the merge `92af9b651c` (pre-fix). After: `e7642d3501`.
- `sweep --test all`, dev, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, probe off, each test `--exact --nocapture
  --test-threads=1`, `TMP_GATE=1`; build 11 min (after) and 10 min (before).

| witness | asks | E / R | diff of TMPGATE lines (ms stripped) |
|---|---|---|---|
| germ_plane_torus_frame::a_nearest_tie… | 9 | 6 / 3 | 0 |
| germ_torus_doors::a_chord_across_the_hole… | 2 | 1 / 1 | 0 |
| a_torus_wall_corner…::the_pierced_ring… | 11 | 3 / 8 | 0 |
| a_torus_wall_corner…::the_lens… | 35 | 3 / 32 | 0 |
| germ_plane_torus_spiric::the_donuts… | 108 | 66 / 42 | 0 |
| germ_plane_torus_spiric::the_one_face_and_seamed… | 435 | 231 / 204 | 0 |
| germ_plane_torus_spiric::the_fat_corner_bars_lens… | 264 | 24 / 240 | 0 |

No `Crosses` anywhere. Every test passed on both sides.

Tour walk (`demos/tour` `embed_walk`, dev opt-level 1, before/after as above): 85 bodies, every `WALK`
line identical; 82 `Embedded`, `bench`/`bench60`/`bench90` `Crosses (FaceKey(1v1)…)` in both.
