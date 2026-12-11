---
id: the-box-walls-are-a-second-signed-axis
kind: issue
title: The session box's BoxWall/BoxAxis is a second spelling of the mate's SignedAxis/TargetAxis, and BoxAxis clashes by name with analysis's
status: open
opened: 2026-12-06
priority: P4
cost: M
---


PR 8504 names the faces of the session box a refusal reaches past with two new topo types:
- `topo::BoxAxis { X, Y, Z }` (`crates/topo/src/session_box.rs:62`);
- `topo::BoxWall { axis, positive }` (`crates/topo/src/session_box.rs:73`), which displays as `+x`, `-y`, ….

Both repeat types editor-core already has:
- `editor_core::mate::orient::SignedAxis` (`crates/editor-core/src/mate/orient.rs:14`) is the same six signed axes, serialized as the same `+x`/`-x` spellings.
- `editor_core::mate::TargetAxis { X, Y, Z }` (`crates/editor-core/src/mate.rs:588`) is the same three axes.

`topo::BoxAxis` also has the same name as `editor_core::analysis::BoxAxis` (`crates/editor-core/src/analysis.rs:797`), which is a parameter box's fixed-or-varying axis and means something unrelated. pncad exposes both: `pncad::topo::*` re-exports all of topo (`crates/pncad/src/topo.rs:57`), and `pncad::analysis` re-exports analysis's (`crates/pncad/src/analysis.rs:59`). A caller importing both crates' preludes gets two `BoxAxis` types that mean different things.

The fix is one signed-axis type below both, in geom-core or topo, used by the session box and by the mate's orientation. The box's version would then take that name, and the analysis's `BoxAxis` would no longer clash. The mate's types are serialized document vocabulary, so moving them has to keep their serde spellings.
