# Review probes of PR 10971, at db6b14f8244

- `half_ball_probe.rs`: six operations a pose, against known volumes, and a box beside its members.
  Copy it to `crates/sweep/tests/` and apply `mutants.patch` there, which adds the
  test binaries `half_ball_probe` and `rimrows` (the PR's own file, alone).
- `mutants.patch`: the switches. `RV=turn` turns the side, `whole`, `kinds`, `noends`,
  `noinside`, `anyend`, `noend`, `norim`, `nodep` drop one part each, `fixdir` gives
  `pair_codes` the side of its second direction, `log` prints what is read.

Run: `OUT=/tmp/o.txt [CASE=win] [SEED=2 DSCALE=0.3] [RV=log] half_ball_probe six_ops --nocapture`.
