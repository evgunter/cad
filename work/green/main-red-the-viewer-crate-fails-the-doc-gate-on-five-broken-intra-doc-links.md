---
id: main-red-the-viewer-crate-fails-the-doc-gate-on-five-broken-intra-doc-links
kind: issue
title: Main red: scripts/doc-gate.sh --workspace-pass fails on the viewer crate, five unresolved intra-doc links
status: open
opened: 2026-12-19
---


`scripts/doc-gate.sh --workspace-pass` exits 1, run by hand on PR 9031's
fix-pass-4 tree. That tree's `crates/viewer` is byte-identical to main
`289bf39827`, so this is main's red. rustdoc rejects `viewer` alone:
- `crates/viewer/src/pane/create.rs:1083`: [`sketch::NOTHING_DRAWN`]
  (no `sketch` in scope; elsewhere the code spells it
  `crate::sketch::NOTHING_DRAWN`);
- `crates/viewer/src/pane/create.rs:2367`: [`Self::create_ui`]
  (`ViewerBehavior` has no such item);
- `crates/viewer/src/pane/graph.rs:316`: [`graph_around`] (not in scope);
- `crates/viewer/src/pane/properties.rs:2143`: [`ToolKind::button`]
  (`ToolKind` not in scope);
- `crates/viewer/src/app.rs:3631`: [`ViewerApp::fit_graph_share`] (no
  such item).

The hosted lint job was green on PR 9031's merge head, so its doc pass
may not reach `viewer` on a diff that does not seed it. That is worth
checking alongside the fix: each link names an item that was renamed,
moved or deleted, or is out of scope.
