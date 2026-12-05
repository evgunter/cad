# Rectangle faces: chart lane against curved lane

This is a measurement and does not merge. Base: `dfa1b3c780` (`tesslane/certificate-decides`).

The seam is `crates/mesh/src/measure.rs`. It has two parts.

- **The switch.** `route_of` sends a doors-certified rectangle without a split side to `Route::Trimmed(Trim::Structural)` when the switch is on. Turn it on with `CAD_MESH_RECTANGLES_ON_CHART_LANE=1`, or per thread from the shadow run.
- **The shadow run.** Set `CAD_RECT_MEASURE_OUT=<dir>` and every `tessellate` call that routes a face to the curved lane is meshed again at δ, 2δ and δ/2, on both lanes. Each face takes the median of `CAD_RECT_MEASURE_REPS` runs. A face the chart lane refuses is kept on the curved lane and the run repeats, so the other faces still get measured. Each lane notes its counts: nu, nv or rows, boundary points off the lattice lines, nodes laid, correction and fold points.

Commands, each run in release with `RAYON_NUM_THREADS=1 CAD_RECT_MEASURE_REPS=3`:

- mesh: `cargo nextest run --release -p mesh --no-fail-fast -j 3` produces `mesh-suite.md`.
- sweep: `cargo nextest run --release -p sweep -j 3 -E "<the 69 modules that tessellate>"` produces `sweep-modules.md`. The filter is the `tests/*.rs` files containing `tessellate` or `assert_sound_and_meshed`.
- tour: `demo-tour tess-budget <csv>` is the body set `docs/TESS-BUDGET.md` is taken on, and it produces `tour-tess-budget.md`.

`python3 analyse.py <dir>` produces the tables. It counts each body once, deduplicated by the curved lane's base-δ mesh digest. Raw data is in `data/`. `pins-mesh.md` lists the mesh suite run with the switch on.
