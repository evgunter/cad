# pinched-plane-vertex: measurement (not for merge)

- census door: `census.sh` over the 90 tests in `census-tests.txt`, with `TMP_GATE` (this branch's first MEASUREMENT commit; `gate.patch` is the origin patch). Before = main `2970819785`; after = the unit at `9a22b18a8f`. `compare.py census-before.txt census-after.txt`: 0 moves, byte-identical.
- mutants: `mutants.patch` applies to `crates/topo/src/injective.rs` at `9a22b18a8f`; run `TMP_MUT=M1..M5 cargo nextest run -p topo --lib -E 'test(/pinched_plane_face|pinched_vertex_with_no_walk|two_pinched_faces|pinched_faces_second_sector/)'`.
