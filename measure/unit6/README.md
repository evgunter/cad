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
  `4feb5ab852` (committed in `539a86a0d0`), after the merges of `tesslane/fold-read` and main and
  the two singular-row fixes. Faces on the chart lane in both columns
  that moved between `after` and `final` (the needle funnels, the
  ringed cones, the lone ring, the memo row's cylinder, the slivered
  NURBS face) mesh the same with `on_their_rows` switched off: the
  merged code moved them, not this unit.
- `fixpass-mesh.jsonl.gz`, `fixpass-sweep.jsonl.gz`: the same runs on
  `7a034270b0`, the fix pass after review (the lift's corner read, the
  merge of main at `99b43edb7c`, F1–F13). `fixpass-*-compare.txt` and
  `tour-compare.txt` are `compare.py`'s whole output against `base-*`.
- `compare.py BASE AFTER [--list N] [--scale S]` (a census directory or
  a `.jsonl.gz` each) is a strict two-sided join on (test, body, δ,
  scale, face); the test's crate prefix (`all::`, `mesh::`, `sweep::`)
  is dropped. A key read on one side with two different values is a
  **collision** and is listed whole, never counted in the table: the
  body key hashes vertex points and faces, not stored rows, so a body
  as built and minted is one key, and a test that meshes one body
  twice with different settings (the corrected and uncorrected grid
  of `an_over_delta_…`) reads one key twice. Mesh: 152 base, 52
  fix-pass collisions; sweep and tour: none. A key on one side only is
  **one-sided** and is listed by test: a test renamed or retired by
  this unit or added by main, a body that changed (a moved witness, a
  minted twin), or a body drawn at random per run
  (`an_annular_tube_through_a_plate`'s azimuths,
  `review_chamfer_r1_probes`' skewed wedge), whose keys differ on
  every run. Mesh: 5,683 base-only and 5,917 fix-pass-only keys;
  sweep 1,365 and 1,899; tour none.
- **Renamed and ported tests** join across the rename through
  `compare.py`'s `RENAMES` map (base name to fix-pass name: the five
  rows ported from the retired lane's unit tests, and the rows this
  unit renamed or merged). With it, the mesh one-sided keys fall from
  5,683 / 5,917 to 133 / 367; what remains one-sided is tests added by
  main or by this unit, and bodies drawn at random per run.
- **Outside the census**: `step-import`'s tests, `pncad-py`'s suite
  and the wild corpus (`demos/wild`) mesh through the same route and
  were not instrumented; their own rows and digests are what covers
  them.
- The tour's census (1,606 face rows per scale, 4,818 rows) is equal
  on every face at δ, 2δ and δ/2.

Runs, release, `RAYON_NUM_THREADS` unset, `-j 4`:

- mesh: `cargo nextest run --release -p mesh --features face-census --no-fail-fast`
- sweep: `cargo nextest run --release -p sweep --features mesh/face-census --no-fail-fast -E '<the 69 tests/*.rs modules that mention tessellate or assert_sound_and_meshed>'`
- tour: `demo-tour tess-budget` with `mesh/face-census` enabled.
