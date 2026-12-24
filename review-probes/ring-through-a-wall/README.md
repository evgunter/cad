Probes of the review of PR 10527 at `3bf48c4536`, against its merge base `ce89b235a3`.

- `run.py head|base <module> [filter]` runs one process a scene against a
  release `pncad` module staged at `/home/user/stage-<head|base>`, and
  `d.py <head.txt> <base.txt>` prints the scenes whose cells, ties, names or
  outcome differ. `CAD_TOLERANCE_EPS` and `EPS`, set alike, choose another ε.
- `s10` and `s5`: two stacked collars with their seams turned apart, cut across
  the joint. `s6`: a ring cut flat. `s1 order`: a ring, a bead over its seam
  and a block, in every member order. `s2`: a split against the same cut by a
  subtract.
- `kernel_probe.rs` is a `sweep` integration test (add a `[[test]]` entry);
  `pending_face_probe.rs` goes inside `merge_faces.rs`'s unit tests.
