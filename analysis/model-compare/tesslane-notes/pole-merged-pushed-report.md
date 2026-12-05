near-pole-circle: MERGED AND PUSHED. Head c02b6b71e7 on tesslane/near-pole-circle. Its subject carries [render]; render lanes dispatch only on a ready PR, so nothing has run yet, and I push nothing more unless you say.

- Merge 98676e2b3c merged PR 8033's head 06c254b763 (main 56e1786ff69). PR 7615's head is not merged.
- Conflicts:
  - The row file: kept PR 8033's 12-02 section, then main's "Evidence: what the density costs", then this unit's sections.
  - route_rows' K row: re-pinned on the merged tree to 0x04c3_a29c_6ff4_6132 (228 vertices, 452 triangles).
  - .config/nextest.toml merged cleanly.
- coincident_end_floors' tighten call now answers a Schedule.
- Re-taken on the merged tree:
  - Folds: only the 1e-7 circle's six cells fold. Tilted d 1e-5 / δ 1e-1, the ringed tube at δ 2e-2, and the rod at gap 1e-4 and 1e-6, δ 2e-2 all mesh and pass volume + winding. Every other probed cell meshes too: 52 sphere cells and 105 rod, tube and cone cells.
  - Nets: far rod median 0.169 s (0.095–0.27); rod at gap 1e-6, 0.16–0.25 s.
  - PR 7573's pair trigger, over sweep's 72 meshing modules (241 tests): +10,290 triangles (0.14%) where main had +413,416 (4.9%). Lens rows 28,720 → 31,364 and 28,516 → 31,096. Only its own witness, snowman::a_cap_thinner_than_delta…, fails with the trigger off.
- Gates on the head:
  - mesh: 598 of 599 at first (release, slow set included); the one red was the K row, now re-pinned, and route_rows passes 8/8.
  - sweep's meshing files: 687 of 692; the 5 that fail, fail identically on the base.
  - Clippy -D warnings (mesh, geom-brep, sweep, all features): clean.
  - scripts/run-gates.sh exits 0; work.py lint is ok; check-slow-set-names exits 0 (103 entries checked, mine among them).
- The PR body follows, trued to this head.
