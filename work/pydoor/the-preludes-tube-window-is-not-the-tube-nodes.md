---
id: the-preludes-tube-window-is-not-the-tube-nodes
kind: issue
title: pncad::prelude::TubeWindow is the sweep door's window, not the one Node::Tube and Node::HollowTube take
status: open
opened: 2026-12-11
priority: P3
cost: M
---

Two public types share the name `TubeWindow`: the sweep door's
`TubeWindow<T>` (`crates/sweep/src/revolve/tube.rs`, `enum TubeWindow`),
which `tube_along_arc` and `tube_along_arc_hollow` take, and the
recipe vocabulary's `TubeWindow<S>` (`crates/editor-core/src/node.rs`,
`enum TubeWindow`), which `Node::Tube` and `Node::HollowTube` hold in
their `window` field.

## The user-facing problem: the prelude spells only one of them

`pncad::prelude` re-exports the sweep door's window (`prelude.rs`
~:420-424, the `pub use sweep::{… TubeWindow …}` of section 3) and
re-exports `Node` from `crate::document` (`prelude.rs` ~:739), but not
the window `Node`'s tube variants hold. A caller who writes a tube
node through the prelude — `use pncad::prelude::*;` and then
`Node::HollowTube { window: TubeWindow::Arc { t0, t1 }, .. }` — names
the sweep door's type and gets a type mismatch. The node's window is
reachable only as `pncad::document::TubeWindow`, which is how
`demos/tour/src/teapot.rs` imports it (unqualified, from
`pncad::document`).

## A separate, local clash

A module that uses both doors — `demos/tour/src/tubewall.rs`, which
calls `tube_along_arc_hollow` and writes its recipe twin
(`recipe_elbow`) — must qualify one of the two, whatever the prelude
exports: it imports the sweep `TubeWindow` from `pncad::sweep` itself,
so the node's is spelled `pncad::document::TubeWindow::Arc` there.
Fixing the prelude does not remove this; only distinct names for the
two types, or one type serving both, would.

**What would close it**: the prelude names the node's window, so a
caller of `Node::Tube` through `pncad::prelude` can spell it without
leaving the prelude. Whether the two types also get distinct names or
merge into one — which is what would retire `tubewall`'s
qualification — is decided alongside, and if it is declined, the
reason is recorded here.
