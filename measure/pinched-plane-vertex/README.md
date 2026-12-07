# pinched-plane-vertex: measurement (not for merge)

- census door: `census.sh` over the 90 tests in `census-tests.txt`, with `TMP_GATE` (this branch's first MEASUREMENT commit; `gate.patch` is the origin patch). Before = main `2970819785`; after = the unit at `9a22b18a8f`. `compare.py census-before.txt census-after.txt`: 0 moves, byte-identical.
- mutants: `mutants.patch` applies to `crates/topo/src/injective.rs` at `9a22b18a8f`; run `TMP_MUT=M1..M5 cargo nextest run -p topo --lib -E 'test(/pinched_plane_face|pinched_vertex_with_no_walk|two_pinched_faces|pinched_faces_second_sector/)'`.

## Fix pass (main 1d8035a288 merged, PR 8644 in)

- census: `census2-main-1d8035a288.txt` (main + the door) against `census2-head-f0eb97d881.txt` (the merge + the door; later heads change rows and docs only): byte-identical (`cmp`), 2923 E / 97 C / 151 R.
- mutants: `mutants2.patch` (a unified diff against `4c98eeb443`'s `crates/topo/src/injective.rs`), `TMP_MUT=M1,M2,M3,M4,M5,M6,M8,M9`.
