# past-corner: the witness traced, and the census door before and after (MEASUREMENT ONLY)

Never merged. Harness: shared-walls' `MEASUREMENT ONLY` commits
(`origin/embedcorner/shared-walls-measure`) merged with main
`a95755803`, then the unit's branch merged (`after`). opt-1 test build
(`local-scripts/test-fast.sh`), `TMP_GATE=1 --nocapture`.

- `witness-before.txt`: the witness test on the harness. Four refusals:
  plane `7v5` × cylinder `10v1` across `15v1`, both `Local`,
  `graph:chosen` on both axes. Two more: `6v1` × `7v5` across `17v3`,
  unparted (shared-walls' row).
- `witness-arc-vs-cells.txt`: a temporary print in `present_curved`
  (since dropped). Per cell and column axis, the arc's chart reach over
  its pieces. The plane's cell `u (1.4854, 1.4869) × v (0.4707, 0.4727)`
  has the arc at `u [1.5747, 1.5811] × v [0.400, 0.420]`. The
  cylinder's cell `u (0.7731, π/4)` has it at `u [1.369, 1.571]`.
  A second temporary print, in model space, sampled the arc 0.101–0.103
  from both stations. The balls are 1.3e-3. `arc_distance_floor` read
  `Conic(0 .. 6.9e-16)` at the plane's station and
  `Conic(3.4e-5 .. 5.7e-4)` at the cylinder's.
- `eleven-*.gate` / `rings-*.gate`: every `TMPGATE` verdict, before and
  after. The eleven are converging-walls' census tests. The rings are
  the 28 tests of `split_section_rings::`.
- `walk-*.txt`: `demos/tour` `embed_walk`, release. One binary with the
  conic floor's old reading behind `PC_MUT=M0` (`before`), unset
  (`after`).
- `cost-*`: the fix pass's cost measurement, the eleven census tests,
  `PC_COUNT=1 TMP_GATE=1`, 4 threads, one binary (this branch's
  `PC_MUT` switches): `M0b` main's floor (no walk; its time is the clean
  re-run, `cost-status2`), `none` the fix (ellipse, spiric, spline
  walked), `CIRC` circles walked too. `*.walks`: the last count of
  walks, pieces visited and walks that ran out of budget.
