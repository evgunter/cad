---
id: main-red-the-nightlys-wasm32-check-stops-at-dev-externals
kind: issue
title: main red: the nightly's wasm32 check stops at getrandom, which dev-externals brings in
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Nightly 51517239357 (main at `b5f71c32d3`, 2026-12-24), job "full suite,
build once", step "wasm32 check (kernel + editor-core)"
(`.github/workflows/nightly.yml:789`): `getrandom` 0.3.4 does not build
for wasm32 without its `wasm_js` backend.

`crates/dev-externals` asks for it. It is a workspace member since
`d1391d3d1d` (2026-12-23), it exists to build test dependencies once,
and the step's `--exclude` list does not name it.

**The cure, checked:** with `--exclude dev-externals` beside the other
three, the same command passes on main (2026-12-24). The kernel and
`editor-core` themselves build for wasm32.

The step is the job's last, so the archive and the shards after it were
not held up; what is lost is the check.
