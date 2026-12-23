---
id: five-doc-links-in-the-viewers-app-half-do-not-resolve
kind: issue
title: five doc links in the viewer's app half name items that do not resolve
status: dispatched
opened: 2026-12-22
priority: P3
cost: E
branch: ux/foot-captions
---


## Finding

Rustdoc over the viewer with its `app` feature, at the doc gate's own
lints, refuses five links:

- `crates/viewer/src/app.rs`: `ViewerApp::fit_graph_share`, a method that
  does not exist.
- `crates/viewer/src/pane/create.rs:1083`: `sketch::NOTHING_DRAWN`.
- `crates/viewer/src/pane/create.rs:2367`: `Self::create_ui`.
- `crates/viewer/src/pane/graph.rs:316`: `graph_around`.
- `crates/viewer/src/pane/properties.rs:2143`: `ToolKind::button`.

All five are on main. A PR's lint job skips the app half
(`scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`), so only
the nightly's full doc gate reads them. Reproduce with

    RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" \
      cargo doc --no-deps --document-private-items -p viewer --features app
