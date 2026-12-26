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
