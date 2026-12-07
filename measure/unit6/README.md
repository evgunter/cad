# Unit 6's per-face census (evidence for review; deleted before merge)

Each row is one face of one `tessellate` call's lane run, before the
join's split: `who` (test binary and name), `body` (a hash of the body's
vertex points and faces), `delta` (the call's δ), `scale` (the run at δ,
2δ or δ/2), `face`, `surface`, `lane` (`Curved`, `Walked`, `Trimmed` or
`Planar`; `none` where the route refused), `tris`, `err` (the refusal's
variant, with `DomainUnread`'s cause) and `at_rest` (on a refusal,
`topo::validate` / `validate_closed` / `validate_geometric`).

The instrument was `crates/mesh/src/face_census.rs` (feature
`face-census`, armed by `CAD_FACE_CENSUS=<dir>`), removed after the
runs: `git show 539a86a0d0:crates/mesh/src/face_census.rs` reads it, and
the tour's runs add `mesh/face-census` to `demos/tour/Cargo.toml`.

- `base-*.jsonl.gz`: the curved lane's column, taken on `5aa54eaf2d`
  (the branch base plus the instrument).
- `after-*.jsonl.gz`: the same runs after the move.
- `final-mesh.jsonl.gz`, `final-sweep.jsonl.gz`: the same runs on
  `4feb5ab852`, after the merges of `tesslane/fold-read` and main and
  the two singular-row fixes. Faces on the chart lane in both columns
  that moved between `after` and `final` (the needle funnels, the
  ringed cones, the lone ring, the memo row's cylinder, the slivered
  NURBS face) mesh the same with `on_their_rows` switched off: the
  merged code moved them, not this unit.
- The body key hashes vertex points and faces, not stored rows, so a
  body as built and minted is one key (`conflicts` in the header line);
  a flip between `OuterOpen` and `Gap` on one key is that collision.
- `compare.py BASE AFTER [--list N]` (a census directory or a `.jsonl.gz`
  each): the table per scale and chart (each body/δ/scale/face
  counted once).
- The tour's census (1,606 face rows per scale, 4,818 rows) is equal
  on every face at δ, 2δ and δ/2.

Runs, release, `RAYON_NUM_THREADS` unset, `-j 4`:

- mesh: `cargo nextest run --release -p mesh --features face-census --no-fail-fast`
- sweep: `cargo nextest run --release -p sweep --features mesh/face-census --no-fail-fast -E '<the 69 tests/*.rs modules that mention tessellate or assert_sound_and_meshed>'`
- tour: `demo-tour tess-budget` with `mesh/face-census` enabled.
