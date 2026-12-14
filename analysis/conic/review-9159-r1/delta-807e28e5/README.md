# Delta read of PR 9159 at `807e28e5d7` (reviewer lane r1)

- `anchor_and_foot_probe.rs`: mounted in `crates/geom-brep/tests/all.rs`; the resolution table, the cylinder mint dump (`R9159_ANCHOR`), and `review_9159_r1_foot_read`. Output: `foot-read-and-resolution-table.txt`, `anchor-judge.txt`.
- `oracle_dump_delta.rs` (mounted in `crates/geom/tests/all.rs`, `R9159_ORACLE`) judged by `../oracle_judge.py` (4 of 12 shards): `oracle-judge-delta.txt`; `height_jets_exact.py`: `height-jets-exact.txt`. Doubles are read from their bits.
- `../diff_dump.rs` head against the merged base `14420e17d8` (base shim): values identical; bounds on vertex-anchored ellipses 0.87 to 1.00 of the base's.
- `../end_pose_probe.rs`: `end-pose-eps*.txt`.
- `run_delta_mutants.py`: `mutants-delta-geom-results.txt`.
