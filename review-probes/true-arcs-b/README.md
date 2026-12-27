# Review probes for PR 11877 (lane b), at head c0d6db2a8b9

Never merged. What is here:

- `probe/`: a crate outside the workspace (its `Cargo.toml` points at a
  worktree of the head beside it, `../head`; copy the head's `Cargo.lock` and
  `rust-toolchain.toml` in). `tests/hunt.rs` draws documents about a point
  where a face touches itself and holds every built volume to an oracle that
  uses nothing of the kernel (`tests/common/mod.rs`). `tests/poses.rs` runs
  boxes of poses against their members. `tests/show.rs` prints named refusals.
- `in-crate/pinch_review_rows.rs`: a row for `topo`'s unit tests, a child
  module of `boolean::pinch` (`#[cfg(test)] #[path = "pinch_review_rows.rs"]
  mod review_rows;` at the foot of `pinch.rs`). It holds `Pinches::read_point`
  to the face's loops, sampled on a small circle.
- `mutants.sh`: six mutants, each run against the PR's four sweep rows.
- `hunt-head.txt`, `hunt-base.txt`: every drawn document's six outcomes at the
  head and at the merge base 65f6af31f0d. `poses.log`: the boxes.

Added later:

- `probe/tests/arcs_oracle.rs` with `read-point-dump.patch`: the patch (scratch
  only) makes `Pinches::read_point` write what it read to the file that
  `PINCH_DUMP` names; the test holds each line to the face's loops in the
  operand, sampled on a small circle. `in-crate/pinch_review_rows.rs` could not
  do this: an operand at rest has one vertex at the point, and the second comes
  of the Boolean's reduction. `merged-rows.log` is its run, on the head merged
  with main c6438114eef.
- `mutants.log`: five of six red; `inside-between-minted` survives.
  `mut-hunt.sh` runs the hunt under that one and under `odd-count-not-a-limit`
  (`hunt-mut-*.txt`).
- `hunt-three*.txt`: the documents with a third tip at the point.
