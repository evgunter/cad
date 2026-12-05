# The second pass: cone rows off, the pole count, refused bodies at rest

Tree: `dfa1b3c780` (= main `9fc42bd473`) + the seam. The seam has three switches:
- `CAD_MESH_RECTANGLES_ON_CHART_LANE` is the first switch, as before.
- `CAD_MESH_CONE_ROWS_OFF=1` stops `trimmed.rs` from laying `lattice_rows` on a cone. `reach_graded`'s fold-guard rows stay in.
- `CAD_MESH_POLE_LEAST=1` makes `repeat_columns` step its count up by one where it would double. This one is for part 2 only.

The shadow run is three-way, at δ, 2δ and δ/2:
- A is main.
- B has rectangles on the chart lane.
- C is B with the cone rows off.

In C, a face that refuses goes back to rows on (non-rectangle) or back to the curved lane (rectangle), and the run is repeated. The refusing run's own notes are kept.

## 1. Cones (tables: `cones-mesh.md`, `cones-sweep.md`; refusal notes: `data/mesh-cone-refusals-debug.jsonl.gz`)

Commands:
- mesh: release, `RAYON_NUM_THREADS=1 CAD_RECT_MEASURE_REPS=3`, `cargo nextest run --release -p mesh -E 'not test(=sizing_theorem_rows::round_inputs_never_refuse)'`.
- sweep: the 69-module filter.
- refusal notes: debug, reach_probes and split_rulings.

Groups:
- α < 5° first.
- Then the apex ratio: the least over the greatest distance from the apex, taken over the face's mesh points. A ratio of 0 means the face reaches the apex. Below 0.1 counts as "near apex".

## Pins (mesh, release)
- Both switches on at default ε: 40 failed, against 34 with the first switch alone.
- At 1e-6: both off, 588 passed; both on, 37 failed. These are the default-ε 40 less three:
  - quadric_pair_sections::a_loops_edges…
  - reach_probes::a_quarter_turn_needle_funnel…
  - split_rulings::a_cone_band_shorter…
- 1e-12: see the report.

## 2. Pole count
See the report. Confirmed on the debug build with `CAD_MESH_POLE_LEAST=1` (`data/pole-least-debug.jsonl.gz`).

## 3. At rest (`data/at-rest-probes.txt`)
Printed by `tests/common/at_rest_probe.rs` and the probes beside each row, once without the switch and once with it.
