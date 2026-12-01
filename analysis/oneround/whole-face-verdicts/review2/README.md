# Second review of PR 7931: probes, meter, mutants

Nothing here is wired into a crate, so the frozen head builds as it is.

- `review2_probes.rs`: goes in `crates/topo/src/splitting/` with `#[cfg(test)] mod review2_probes;` in `splitting/mod.rs`.
- `review2_gate_probe.rs`: goes in `crates/topo/src/boolean/` with `#[cfg(test)] mod review2_gate_probe;` in `boolean/mod.rs`.
- `review2_wfv_probes.rs`: goes in `crates/sweep/tests/` with a `#[path]` line in `tests/all.rs`.
- `meter.py <worktree>`: the meter (geom-brep only, inert without `R2_METER`).
- `mutants/<name>.py <worktree>`: one mutant each; `mutants/run.sh` applies, runs topo's `ci` profile, restores.
- `out/`: what the probes printed.
