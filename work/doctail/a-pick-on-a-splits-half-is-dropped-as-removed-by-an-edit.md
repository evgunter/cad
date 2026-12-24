---
id: a-pick-on-a-splits-half-is-dropped-as-removed-by-an-edit
kind: issue
title: the blend and shell tools drop a pick on a split's half the frame after it, and say that an edit removed it
status: open
opened: 2026-12-23
priority: P2
cost: M
---

With the blend tool open, a click on an edge of a split's half is held for
that frame. On the next the tool drops it and says "blend tool: an edit
removed all or part of 1 of the picked edges from *the split*; the tool
dropped what went and still holds 0". Nothing was edited.

`BlendTool::reconcile` asks which of its names are still edges of the
target **node** (`crates/viewer/src/blend.rs:876`), by
`pncad::select::all_edges`. A split's halves are two reads with a table
each, and a split named alone has none (`all_bodies`' own doc,
`crates/editor-core/src/names/mod.rs`), so the answer is always the empty set. The
shell and draft tools ask the same of faces (`FaceList::reconcile`,
`crates/viewer/src/facelist.rs`), read in the code and not run.

Main does this too; PR 10254 changes neither. Its row
`a_let_go_edge_leaves_its_one_body_selected` (`crates/viewer/src/app.rs`)
delivers both of its clicks in one batch on a half for this reason, and
leaves `Select all edges` out there.

## Fix

A blend's target is a node and names no half, so what is owed at least is
the reason: the pick refused where it is made, saying that a half is not
blended here. Or the target names the half (`BodyRead` can), and the
survival step asks about that body.
