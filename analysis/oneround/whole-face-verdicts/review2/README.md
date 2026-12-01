# Second review of PR 7931: probes, meter, mutants

Nothing here is wired into a crate, so the frozen head builds as it is.

- `review2_probes.rs`: goes in `crates/topo/src/splitting/` with `#[cfg(test)] mod review2_probes;` in `splitting/mod.rs`.
- `review2_gate_probe.rs`: goes in `crates/topo/src/boolean/` with `#[cfg(test)] mod review2_gate_probe;` in `boolean/mod.rs`.
- `review2_wfv_probes.rs`: goes in `crates/sweep/tests/` with a `#[path]` line in `tests/all.rs`.
- `meter.py <worktree>`: the meter (geom-brep only, inert without `R2_METER`).
- `mutants/<name>.py <worktree>`: one mutant each; `mutants/run.sh` applies, runs topo's `ci` profile, restores.
- `out/`: what the probes printed.
- `compare-meter.sh <base.tsv> <head.tsv>`: compares two meter files; `out/meter-topo-ci-base-vs-head.txt` is its output over topo's `ci` profile.
- The roster probe is one row appended to `crates/topo/tests/recourse_roster.rs` in each worktree: it prints `roster_violations(&src(), &census, CARRIERS, Some(INDIRECT))` alone (`out/roster-violations-*.txt`).
- `compile-fail-crate/`: the seven compile-fail snippets and a positive control as bins (`Cargo.toml.txt` is its manifest, renamed so nothing walks it).
- `mutants/run.sh` touches what it restores: a restore by `mv` keeps the old timestamp and cargo then keeps the mutated build.
