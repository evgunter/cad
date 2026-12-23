# Probes of the no-run-gate review

- `crates/topo/src/near_run_bodies/review_probe.rs`: plane bodies across the band's edge against a closed-form oracle, both scalars.
- `crates/topo/src/review_poly.rs`: the same bodies, and the neck, reachable from an integration target.
- `crates/sweep/tests/review_curved.rs`: door-built bodies (`--test review_curved`).
- Mutants are behind `REVIEW_MUT=<name>` (`rmut` in `crates/topo/src/lib.rs`); `mut.py` is the patch that puts them in, `run.sh` the runner.
- `exact.py` judges the `ROUND` lines of `probe_rounding` in exact arithmetic.
