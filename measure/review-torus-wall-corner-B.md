# REVIEW-B (torus-wall-corner, PR 8053, frozen head d9a75f535) — census door

MEASUREMENT ONLY. Harness: `origin/embedchart/torus-wall-corner-measure` (37264eb70b) merged with d9a75f535
(conflict in `reading`'s line arm resolved keeping both the probe arm and `Line(c, false)`); "before" = the
same tree with the PR's `injective.rs` diff reverse-applied (3-way, harness kept). `sweep --test all`, dev
opt-level 1, `TMP_GATE=1`, probe off, `--nocapture`, 3 threads, filters
`torus spiric ring donut lens` + six plane-conic/curved modules; 3000 s cap (275 of 578 tests finished on
both sides).

- 275 tests finished on both sides, pass/fail identical (9 FAILED on both: harness/main drift, not the diff).
- 14,468 asks on 260 gate keys byte-identical (verdict and receipt, `ms` stripped).
- 4 gate keys differ, verdict kinds and counts identical; only the refusing pair / receipt moves
  (deterministic: the before binary twice gives 0 diff lines, before vs after 38 on the donuts):
  `germ_plane_torus_spiric::the_donuts_spiric_poses_build_their_true_bodies` (67 E / 42 R),
  `germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body` (25 E / 240 R),
  `germ_plane_torus_spiric::the_one_face_and_seamed_tori_s_spiric_poses_answer_as_the_donuts` (232 E / 204 R; not in the PR's witness list),
  `a_torus_wall_corner_waits_on_the_planes_side::the_lens_waits_on_its_caps_plane` (36 R).
- No ask moved to `Embedded`; no `Crosses` moved.
