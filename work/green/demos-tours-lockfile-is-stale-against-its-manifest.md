---
id: demos-tours-lockfile-is-stale-against-its-manifest
kind: issue
title: ci.yml builds the excluded roots without `--locked`, so a stale lockfile drifts unseen
status: open
opened: 2026-11-22
priority: P3
cost: E
---



## Finding

From EMBED's lane `embed/remeter` (2026-11-22), which built the tour's
walk (`cargo run --release --example embed_walk` from `demos/tour`) on
main `289a9a517`, `0cae9969f` and `ae076e050`.

Each build leaves `demos/tour/Cargo.lock` modified: cargo adds one line,
`"quantity"`, to one package's dependency list. With `--locked` it
refuses instead:

```
$ (cd demos/tour && cargo metadata --locked --format-version 1)
error: cannot update the lock file …/demos/tour/Cargo.lock because --locked was passed to prevent this
```

So the committed lock does not match the manifests it locks. Every lane
that runs the walk meets a dirty checkout, and has to restore the file
or carry an unrelated change.

## What is needed

The lock regenerated and committed, and whatever let it drift found: the
PR gate lints and tests `demos/tour` only when a diff touches it
(`docs/prompts/implementer-discipline.md`), so a workspace crate gaining
a dependency does not ask the tour's lock.

## 2026-12-07: three more roots, same class (from TESSLANE)

Found by a TESSLANE reviewer on PR 8686 and re-measured by the
orchestrator on main `312747b9e04` with
`cargo metadata --locked --offline --format-version 1` in each excluded
root: `tools/tess-meter`, `tools/k-lint` and `benches` refuse ("cannot
update the lock file … because --locked was passed"); `demos/tour`,
`demos/wild`, `tools/tess-lint` and `interval-transcendentals` pass.

- `tools/tess-meter` and `benches`: the `topo` entry lacks `"libm"`.
  `crates/topo/Cargo.toml` gained `libm = { workspace = true }` in
  `f023adc9` (2026-12-05, by `git log -S`, the reviewer's read).
- `tools/k-lint`: lacks `strum` and its proc-macro tree.

The three locks are regenerated in the PR that adds this section
(additions only; `tools/k-lint`'s new entries are held to versions a
committed lock on main already carries). What let them drift is as
above and is not fixed there: `ci.yml`'s tools step runs plain
`cargo test` in each root, with no `--locked`, so the runner rewrites
the lock silently and nothing goes red.

2026-12-24 (tracker clean-up): P2 → P3. The locks are regenerated; what is left is the guard, `--locked` in `ci.yml`, which still has none.
