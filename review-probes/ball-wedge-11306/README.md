# Review of PR 11306 at `fcb933e7df`, against its merge base `fb0b155c24`

- `zz.rs` goes to `crates/sweep/tests/`, with a `[[test]]` entry (`name = "zz"`,
  `harness = false`). It reads scenes from `PROBE_FILE`, and prints each
  result's volume and what `validate_geometric` and
  `validate_pseudomanifold` say.
- `trace_and_trial.patch` prints what becomes of each waiting hole (`TIE_…`),
  and holds a trial cure marked `TRIAL` in `LoopLegs::sliver_width`.
- Scenes: `gen5.py ball|any|multi|thin <n> <seed>` (sets g1 to g4: 60 1,
  120 2, 60 3, 30 4), `gen6.py 50 5` (g5, a side a hair off the seam),
  `gen7.py 80 6` (g6, holes that the wedge's sides touch or cross).
- `j5.py <outputs>` holds each volume to the clear seam's and to
  inclusion-exclusion; `c5.py` compares two builds.

## The last look, at `1fa32bf4b8` against `6761066bee`

- `gen8.py lemon 40 8` (g7), `gen8.py hair 60 9` (g8: a side 0.5 to 20 ε off
  the seam), and `gen8.py hair 40 10 1e-6` (g9, with `CAD_TOLERANCE_EPS=1e-6`).
  Every lemon refuses before the joins, on the PR and on main.
- `b3.sh` builds the harness for both commits, and `all.sh` runs the nine sets.
