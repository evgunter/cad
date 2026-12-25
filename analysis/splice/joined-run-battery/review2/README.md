# The second review's confirmation probes (PR 10816 at `d351fb5534d`)

Not built by the workspace. Put `rv3_bars.rs` and `rv3_misses.rs` in
`crates/topo/src/boolean/` as modules of `reduce.rs`, and `rv3_census.rs` in
`crates/topo/src/census/` as a module of `census.rs`. `CAD_TOLERANCE_EPS` is
the `ε`.

- `rv3_bars` (`RV_FAM` 1 to 5, `RV_SEED`, `RV_N` poses, `RV_ONLY` one pose,
  `RV_CUBIC`): a bar's ridge over a wedge's corner, a thin wall, a notch, a slot
  inside the face, two notches. Either end of the ridge is the one in band, at
  0.15 to 0.97 zero bands. Volumes by clipping. It prints what `bars.rs` does.
- `rv3_misses`: a cubic that leaves the side its end is on and comes back.
- `rv3_census`: records of an edge that a face holds over a run of it alone.

Two rows in `planar_lane_rows.rs` on this branch are red at `d351fb5534d` and
green on main `9b37f8498b`, at ε 1e-6, 1e-9 and 1.37e-12.
