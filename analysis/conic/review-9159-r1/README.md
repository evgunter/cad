# Review probes: PR 9159 (`conic/anchor`) at `4f1cd433ea`, reviewer lane r1

Throwaway sources, kept so a delta read can re-run them. None is a suite row.

- `diff_dump.rs` + `shim_head.rs` / `shim_base.rs`: every conic reading's bits on
  circles, centre-held and vertex-anchored ellipses (replace `SHIM`, mount in
  `crates/geom/tests/all.rs`, run with `R9159_DUMP=<file>` on head and on the base,
  compare).
- `oracle_dump.rs` + `oracle_judge.py`: arc-held ellipses at general phases
  judged at 60 digits (mpmath); `oracle-judge-merged.txt` is the result.
- `anchor_probe_it.rs` + `anchor_judge.py`: the cylinder's anchored mint
  (`crates/geom-brep/tests/`, `R9159_ANCHOR=<file>`); `anchor-judge.txt`.
  It also holds `review_9159_r1_held_resolution_moves_with_the_part`.
- `end_pose_probe.rs`: the two `BUILDS` rows of `sweep::section_end_poses`
  under perturbation (`crates/sweep/tests/`); `end-pose-eps*.txt`.
- `run_geom_mutants.py`, `run_downstream.py`: the mutants; `mutants-*.txt`.
