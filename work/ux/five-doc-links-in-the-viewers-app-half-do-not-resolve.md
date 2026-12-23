---
id: five-doc-links-in-the-viewers-app-half-do-not-resolve
kind: issue
title: five doc links in the viewer's app half name items that do not resolve
status: closed
opened: 2026-12-22
priority: P3
cost: E
branch: ux/foot-captions
closed: 2026-12-23
pr: 10006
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

## Read again, 2026-12-23

`scripts/doc-gate.sh` over every root on main at 53596a168 refused ten
things, all in the viewer and the tour: the first four above,
`SpokenNode` (`display.rs`), `DocSession::staged` (`session/product.rs`),
`asked_corners` and `Self::ui` (`app.rs`, `pane/viewport.rs`), a
`<file>` read as an HTML tag (`app/leave.rs`), and `crate::gated`
(`demos/tour/src/probe.rs`). `ToolKind::button` had gone. The
`ux/foot-captions` branch fixes them all, and the gate passes there.

**Can a pull request read the app half at little cost? Yes, in the
`viewer` job, for about a minute. Not cheaply in the lint job.**

- **In the `viewer` job.** Its clippy step has already checked the
  toolkit, so what is left is the viewer's own docs. The nightly's viewer
  job already runs that pair, `cargo doc -p viewer --all-features
  --no-deps` after the same clippy: 41, 46, 51, 54, 57 and 58 s on the
  six scheduled runs from 2026-12-17 to 22. It passes over dead links, as
  it does not deny warnings. The step that would read them:

      RUSTDOCFLAGS="-D warnings -A rustdoc::private_intra_doc_links" \
        cargo doc --no-deps --document-private-items -p viewer --features app

  It reads the library alone. The binary and the examples, with `--bins
  --examples`, took 1 min 41 s more on a four-core container that was
  also running another build, and all of this row's links in the viewer
  are in the library.
- **In the lint job**, by dropping `--skip-viewer-toolkit`. That job
  checks nothing of eframe and wgpu, so it would pay for the toolkit
  first: 2 min 18 s (3 min 27 s of processor time) on the same container,
  against 11 s with the toolkit already checked. A cache would take that
  off, at the price of a larger one. Its rustdoc step took 314 s on the
  one run looked at. The skip is Ev's ruling of 2026-09-11
  (`scripts/doc-gate.sh`), so dropping it is Ev's to decide.

The `viewer` job runs only for a pull request that touches the viewer or
what it is built from, so a link broken any other way still waits for the
nightly. The workflow is not changed here.

## Closed (2026-12-23)

PR 10006 mends the links. The nightly is what reads the links of the app's
half: what a check on each pull request would cost is above.
