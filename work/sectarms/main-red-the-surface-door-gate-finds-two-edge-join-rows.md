---
id: main-red-the-surface-door-gate-finds-two-edge-join-rows
kind: issue
title: Main red (slow set): topo's surface-door gate names two rows of edge_join.rs since PR 10296
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P2
cost: E
pr: 10351
---


`live::tests::the_public_surface_door_is_read_only_outside_the_crate`
(`crates/topo/src/live.rs:2310`) is red on main. It names
`boolean/edge_join.rs`, whose rows call `Body::face_surface` at lines 4283
and 4333. Both calls came with PR 10296 (`13f0d92346`, `a69fa25a57`).
Found by OVOID's meeting-kind lane in its slow run, on its merge of main
at `0e1abbc94e`. The file is the same there as on main.

The gate reads source text and is in the slow set, so a PR's own gate does
not run it.

**What done is.** The two rows read the face through its view, as the rest
of the crate does, and the gate passes.

**Done (PR 10351).** Both rows read the face through its view
(`Body::face`), and the gate passes.
