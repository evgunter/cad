# Review probes for PR 10682 (never merge)

Against `e0c292b897` and its merge base `214839a046`, eps 1e-9, `f64`.

- `draws.rs`: the generators, one line a split. Copy it to
  `crates/sweep/tests/`, include it from a small test root and add a
  `[[test]]` for that root to `crates/sweep/Cargo.toml`. `KIND`, `FROM` and
  `TO` pick the draws (`ball drum rod cone comb flat mouth flush`).
- `run.sh` runs shards of it, `cmp.py` compares two outputs.
- `mutants.patch`: the mutants, switched by `MUT=`: `nosided` (no side
  read), `norotate`, `reread`, `noskip` (an arc in the plane never stands in
  for a chord), `record` (the first pair is joined next), with `recsort`
  (pairs in null-edge record order) or `last` (pairs reversed).
- `out/`: what each run printed. `side-read-only` is a trial that read the
  side of a ring divided by one chord and left the skip alone.

The pose that refuses: `mouth` 3, 4 and 6, `floor` and `roof` (`S1`, the
seamless drum with one pocket, cut flush with the pocket's floor or roof).
