---
id: main-red-the-public-surface-door-gate-names-lens-rest-rows
kind: issue
title: Main red (slow set): the public surface door gate names splitting/lens_rest_rows.rs
status: open
opened: 2026-12-23
priority: P2
cost: E
---

`live::tests::the_public_surface_door_is_read_only_outside_the_crate`
(`crates/topo/src/live.rs:2314`) panics: "the public surface door read
inside the crate: [crates/topo/src/splitting/lens_rest_rows.rs]". The read
is `body.face_surface(f)` at `lens_rest_rows.rs:105`, on main `4ba4d62e21`.
Read on the merge of main `6fbcbd9eca` in PR 9817, which touches neither
file.

Fix: read the surface through the crate's own door (`FaceView::surface`),
as the earlier rows for this gate did.
