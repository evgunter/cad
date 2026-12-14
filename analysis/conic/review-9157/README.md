# Reviewer probes, PR 9157 (`conic/three-doors`) at `25c48fa6`

- `probe/`: a standalone crate (path deps on this checkout). `cargo run -- 20000` hunts for a
  pair `Conic::same_locus` reads one whose `Conic::pairing_gap` is not `(0, 0)`, measures the
  derived centre's exact height over an arc-held ellipse's stored plane, and reads one circle
  under two seams. Output: `hunt-25c48fa6.out`.
- `ring_probe.rs.txt`: a test module appended to `crates/topo/src/ring_path.rs` for one run
  (`misses_in_plane` on one circle under two seams, each radius, two tolerances). Outputs:
  `ringprobe-25c48fa6.txt`, `ringprobe-main-3f4a1d915d.txt`.
- `seeds.txt`, `fuzz.sh`: the 32 seeds and the loop that ran
  `curve_pair::pose::window::oracle::each_window_reading_holds_on_a_dense_distance` at each.
  `fuzz-seeds-results.txt`: exit per seed on the head and on the main parent `3f4a1d915d`
  (`mainclean` lines: re-run in a separate target directory). `fuzz-red-draws-main-3f4a1d915d.txt`:
  the contradicted draws of the seven red seeds, as main prints them.

## At `c09770c4` (two circles' `circle_gap`)
- `probe-c09770c4/`: `cargo run -- 30000` reads two circles' `pairing_gap` against a sampled locus
  distance (1,440 samples each way), against the ellipse arm on the ellipses of the radii twice,
  against a near-circular ellipse, and on a twin whose axis is re-squared. Output:
  `circle-gap-c09770c4.out`.
- `ring_probe-c09770c4.rs.txt`: appended to `crates/topo/src/ring_path.rs` for one run; output
  `ringprobe-c09770c4.txt` (`misses_in_plane`, six kinds of twin, r = 1…1e8, two tolerances).
