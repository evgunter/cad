---
id: the-preludes-tube-window-is-not-the-tube-nodes
kind: issue
title: pncad::prelude::TubeWindow is the sweep door's window, not the one Node::Tube and Node::HollowTube take
status: open
opened: 2026-12-11
---


Two public types share the name `TubeWindow`: the sweep door's
`TubeWindow<T>` (`crates/sweep/src/revolve/tube.rs`, `enum TubeWindow`),
which `tube_along_arc` and `tube_along_arc_hollow` take, and the
recipe vocabulary's `TubeWindow<S>` (`crates/editor-core/src/node.rs`,
`enum TubeWindow`), which `Node::Tube` and `Node::HollowTube` hold in
their `window` field. `pncad::prelude` re-exports only the first
(`crates/pncad/src/prelude.rs`, the `pub use sweep::{… TubeWindow …}`
in section 3), while it re-exports `Node` itself from
`crate::document` in the same file.

So a caller who writes a tube node through the prelude —
`use pncad::prelude::*;` and then `Node::HollowTube { window:
TubeWindow::Arc { t0, t1 }, .. }` — names the sweep door's type and
gets a type mismatch. The recipe's window is reachable only as
`pncad::document::TubeWindow`. Met writing the recipe twin in
`demos/tour/src/tubewall.rs` (`recipe_elbow`), which spells it fully
qualified because that module also holds the sweep door's window;
`demos/tour/src/teapot.rs` imports it from `pncad::document` instead.

**What would close it**: the prelude gives the node's window a name a
caller of `Node::Tube` can reach without leaving it — whether by
distinct names for the two types, by one generic type serving both, or
by another spelling — and the tour's two call sites lose their
qualification.
