# Probes of the review of PR 10929 (never merge)

- `draws.rs`: copy to `crates/sweep/examples/r10929_draws.rs`, then
  `cargo run -p sweep --example r10929_draws -- / 200`. Bodies cut by a plane
  that holds an edge of them; each half checked at rest, summed, and held
  against the half-space Boolean (`NO_ORACLE=1` skips that). `interval` in
  place of `/` runs the poses at `Interval`.
- `draws-base.txt`, `draws-head.txt`: its lines at 014d6af59a and 065fd10ecc.
- `rows.rs`: the PR's two rows alone, as an example's tests.
- `mutants.patch`: `runs_as_paired` with `R10929_MUT` = `any`, `never`, `flip`,
  `other`, `nosite`, `noplus`, and `R10929_ASK` to print each question.
