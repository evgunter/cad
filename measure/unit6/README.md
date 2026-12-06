# Unit 6's per-face census (evidence for review; deleted before merge)

Each row is one face of one `tessellate` call's lane run, before the
join's split: `who` (test binary and name), `body` (a hash of the body's
vertex points and faces), `delta` (the call's δ), `scale` (the run at δ,
2δ or δ/2), `face`, `surface`, `lane` (`Curved`, `Walked`, `Trimmed` or
`Planar`; `none` where the route refused), `tris`, `err` (the refusal's
variant, with `DomainUnread`'s cause) and `at_rest` (on a refusal,
`topo::validate` / `validate_closed` / `validate_geometric`).

The instrument is `crates/mesh/src/face_census.rs` (feature
`face-census`, armed by `CAD_FACE_CENSUS=<dir>`).

- `base-*.jsonl.gz`: the curved lane's column, taken on `5aa54eaf2d`
  (the branch base plus the instrument).
- `after-*.jsonl.gz`: the same runs after the move.
- `compare.py BASE AFTER [--list N]` (a census directory or a `.jsonl.gz`
  each): the table per scale and chart (each body/δ/scale/face
  counted once).
- The tour's census (1,606 face rows per scale, 4,818 rows) is equal
  on every face at δ, 2δ and δ/2.

Runs, release, `RAYON_NUM_THREADS` unset, `-j 4`:

- mesh: `cargo nextest run --release -p mesh --features face-census --no-fail-fast`
- sweep: `cargo nextest run --release -p sweep --features mesh/face-census --no-fail-fast -E '<the 69 tests/*.rs modules that mention tessellate or assert_sound_and_meshed>'`
- tour: `demo-tour tess-budget` with `mesh/face-census` enabled.
