---
id: main-red-census-rs-two-doc-links-fail-the-doc-gate
kind: issue
title: Main red: two doc links in topo's census.rs fail the doc gate
status: open
opened: 2026-12-24
priority: P0
cost: C
---

`scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` refuses `topo` on main
at `259ccde779`, on two links in `crates/topo/src/census.rs`:

- line 1059: ``[`confirm_only`]`` names both a function and a module
  (`rustdoc::broken-intra-doc-links`). The same link at line 14959 says `fn@`.
- line 1077: ``[`k_stats::unlogged`](geom_core::k_stats::unlogged)`` has a
  redundant target (`rustdoc::redundant-explicit-links`).
