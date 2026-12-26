# Review of PR 11330: what is here

Probes for the frozen head `ec8cbea111`. Nothing here is part of the suite
but `crates/sweep/tests/draft_beside_review.rs`, which `tests/all.rs` lists.
It was built and run through the small root below, never inside the
aggregated binary, and it was not run through clippy.

- `rev_root.rs`: a test root holding `draft_beside.rs` and
  `draft_beside_review.rs` alone. Copy it to `crates/sweep/tests/`, and add
  to `crates/sweep/Cargo.toml`:

  ```toml
  [[test]]
  name = "rev_root"
  path = "tests/rev_root.rs"
  ```

- `rev_perf.rs`: what a draft costs alone and beside others. It reads
  nothing the PR added, so it builds on the PR's base too. Listed the same
  way.
- `planted-faults-and-timers.patch`: `git apply` it on the frozen head. Each
  fault is off until `REV_MUTANT=<name>` names it. `REV_TIME=1` prints what
  `carried_records` and `added_material` cost, `REV_TRACE=1` the place a
  pair was found at, `REV_BRANCH=1` what each cell read.

The random row takes a seed (`CAD_FUZZ_SEED`), and `REV_DRAW=<n>` replays
one draw of it; `REV_AT=x,y,z` then says how that place stands to each solid.
