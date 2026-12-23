---
id: main-red-two-topo-source-gates-name-props-rs-since-pr-9949
kind: issue
title: Main red (slow set): topo's edge-view and surface-door gates name props.rs since PR 9949
status: open
opened: 2026-12-23
priority: P2
cost: E
---


Found by PR 9898, which does not touch the file, on its merge of main at
`12f52b1ff8`. Two rows of `crates/topo/src/live.rs` are red there:

- `live::tests::the_public_surface_door_is_read_only_outside_the_crate`
  names `topo/src/props.rs`, where `Body::face_surface` is called
  (line 6910).
- `live::tests::production_reads_an_edges_curve_only_through_the_view`
  names `topo/src/props.rs:7062`, `edges_with_exits`, which reads
  `.curves.get(` raw. It also names `run_edges`, still listed though it
  reads no curve raw.

Both rows passed at the merge of main at `82c8b566b3`. The calls came in
between with PR 9949 (read from the history, not bisected), and both are
still in `origin/main`'s `props.rs` on 2026-12-23. The gates read source
text and are in the slow set, so a PR's gate does not run them.

**What done is.** `props.rs` reads the surface and the curve through their
views, or the reader is listed with its reason, and `run_edges` leaves the
list.

**More sites (BOXES, 2026-12-23, PR 10081's gate, run 51448088853; its diff touches none of them).** The surface-door gate also names `topo/src/lib.rs`, which reads `body.face_surface(face)` since `2abbdb08f7`. The edge-view gate also names `topo/src/mirror.rs:164` and `:195`, `place_stated_images`.
