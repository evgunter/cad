---
id: main-red-rustdoc-rejects-two-redundant-evidence-links-in-ray-walk-rs
kind: issue
title: Main red: rustdoc rejects two redundant explicit links to Evidence in topo's ray_walk.rs
status: closed
opened: 2026-12-23
priority: P1
closed: 2026-12-23
cost: C
---

`scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit` fails on
`rustdoc::redundant-explicit-links` at two doc comments of
`crates/topo/src/ray_walk.rs`, both spelled
`` [`Evidence`](geom_core::ladder::Evidence) `` where the label already
resolves: the one on a reading's order, and the one that opens
"`Evidence`'s ranking of what the rays".

Seen on PR 9982's branch at dfae92dd4, which does not touch the file;
main's text is the same. A failing crate stops the pass, so crates after
`topo` may hold more.

**Done when** both are written `` [`Evidence`] `` and the pass runs to its
end.

**Closed 2026-12-23 (GREEN orchestrator):** both links read `` [`Evidence`] `` on main since `cd90c4aa7e`.
