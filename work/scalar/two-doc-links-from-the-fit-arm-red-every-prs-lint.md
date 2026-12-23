---
id: two-doc-links-from-the-fit-arm-red-every-prs-lint
kind: issue
title: two broken doc links on main fail the lint job's rustdoc step on every PR that builds the workspace docs
status: open
opened: 2026-12-23
priority: P1
cost: C
refs: [9245]
---

Main at `da3259ed30` fails `scripts/doc-gate.sh --workspace-pass`, so
every PR whose lint job builds inherits the red. It was met on PR 9928,
which touches neither crate. Both links arrived with PR 9245:

- `crates/geom-brep/src/pcurve_cache/dependent_mutants.rs:2` links
  `super::mutants`, a `#[cfg(test)]` module, from one that `test-support`
  also turns on.
- `crates/topo/src/pcurves/decision.rs:1652` links `Arrived::point`,
  a `#[cfg(test)]` function, from a type every build has.

A doc build has no `cfg(test)`, so neither resolves; naming each in plain
code font fixes it. Reproduced on main's own tree with the gate's lints
(`cargo doc --all-features --document-private-items`).
