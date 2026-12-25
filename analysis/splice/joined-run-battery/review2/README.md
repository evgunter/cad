# The second review's probes and mutants (PR 10816)

Against `a3f356fcb`, not built by the workspace. Apply `mutants.patch`, put
`rv2.rs` in `crates/topo/src/boolean/`, and leave out what the patch adds to
`crates/sweep/tests` and `planar_lane_rows.rs` (the battery, and an early copy
of a row that is on this branch).

- `RV_MUT` switches a mutant on: 1 reads no joined run, 2 takes another place
  than the nearest, 3 leaves out `unread_to`, 4 leaves out a place past the
  root and within the gap of it, 5 goes on from the next face after a split,
  6 re-reads the whole stretch and not the run, 8 leaves out the search on a
  run, 9 the refusal of a stretch not read, 10 reads past the root, 11 takes
  out the arm for both ends on a wall. 8 and 9 turn no committed row red.
- `rv2_plane`, `rv2_wall`, `rv2_sharp`, `rv2_*_scalars`: one face read, held to
  plane geometry. `rv2_loop`: the split loop on one face.
- `rv2_bodies`, `rv2_bars`: bodies held to volumes by clipping. The operations
  that main builds and `a3f356fcb` does not are `RV_NEAR=60 RV_SEED=3
  RV_N=5000`, `rv2_bars`, at ε 1e-9: 15 of 5,000.
