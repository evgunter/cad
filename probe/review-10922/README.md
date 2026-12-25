Harness of the review of PR 10922. Never merged.

- `setup.sh <name> <rev>` makes a worktree `/home/user/rev-<name>` with
  `census/review_heights.rs` built under `test-support`, and a runner crate
  `/home/user/run-<name>`. Build it with `env.sh` sourced; `run draws` takes
  `RS` (first seed), `RN` (count), `RB=0` (no box), `RL=1` (face pairs read),
  `RNEAR=1` (near poses only) and `ROUT` (output file).
- `compare.py <head> <other>` compares two outputs, seed by seed.
- `open.py <draws>` counts the boxes called open whose sampled members all
  refuse for good.
- `run pairs` (`RN` its count) checks the rule of a refusal pair by pair
  against its members; `run pushed` (`RS` a seed) prints what a box pushes.
- `drive.*` is the driven document's runner, its paths on `rev-new`.
- `draws-*.txt` are seeds 0 to 1499 at b9b4887d2d and at ce4792681b, and 0 to
  699 at the merge base, face pairs not read.
