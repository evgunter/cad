# The gate's speed against main, on a random sample

- `draw.py`: how the 300 tests were drawn (seed 20261223) from the tests
  of `sweep::all` both builds have; `draws.txt` is the draw in order. `<scratch>` stands for the folder it ran in.
- `used.txt`: the first 200 draws that pass on both builds.
- `per-test.tsv`: one run of each draw on each build. `main` is main at
  `d5ecb6ac71`; `gate` is `embedgate/speed-on-the-gate` at `2d49538bf2`,
  the gate with PRs 10011, 10064 and 10109 on it.
  Over `used.txt`: main 271.2 s of processor time, gate 994.3 s.
- `sliver-19.txt`: the slow tests used to measure the strip rule, plus one
  that does not change with it.

One test runs as `<sweep all binary> --exact <test> --nocapture
--include-ignored`, from `crates/sweep`, with `CARGO_MANIFEST_DIR` set to
that folder.
