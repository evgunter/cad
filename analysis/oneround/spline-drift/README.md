# U2 (`oneround/spline-drift`): base against head

Base `7e37b47ce7` (main at the merge), head `7d606a9e3f` (the branch at
its merge of that main). Not product code: the battery files are
dropped into each tree by `apply.py` beside a decision meter, and
`run.sh` runs them at `CAD_TOLERANCE_EPS` 1e-9 and 1e-12 with
`CAD_FUZZ_SEED=0x5eed0002` on both sides.

- `topo_battery.rs`: `spline_region::read` on knotted rational
  biquadratic sheets 1 to 100 m across, placed 0 to 900 m out, knot
  domains at 0, 1e3 and 1e6, queries on, off by ±0.5 to ±11 ε and near
  the trim; `point_in_solid` on a brick whose top is a rational bump.
- `brep_battery.rs`: spline-point incidence on rational biquadratic and
  bicubic knotted patches 1 to 1000 m across, in the box.
- `battery-moves.txt`: the moves, from `compare.py`.
- `class-body-case16.txt`: one body of the class that newly refuses (a
  point 0.99 ε off the chart, read across the zero band's edge).
