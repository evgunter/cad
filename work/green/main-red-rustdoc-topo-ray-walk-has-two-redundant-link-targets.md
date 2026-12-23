---
id: main-red-rustdoc-topo-ray-walk-has-two-redundant-link-targets
kind: issue
title: Main red: rustdoc refuses topo, for two redundant explicit link targets in ray_walk.rs
status: closed
opened: 2026-12-23
closed: 2026-12-23
pr: 10020
---


Found by SCALAR's mean-width lane on 2026-12-23, after it merged main.

`scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` fails to
document `topo`. `crates/topo/src/ray_walk.rs` writes
``[`Evidence`](geom_core::ladder::Evidence)`` twice (lines 143 and 220)
where `Evidence` already resolves to that item, and
`rustdoc::redundant_explicit_links` is an error under the gate's
`-D warnings`. The gate passed on the same branch before the merge, and
the branch changes nothing in `topo`. The file's last commit on main is
`fa0cea5aa`.

Fix: drop the two explicit targets.
