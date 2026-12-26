---
id: three-enums-say-convex-or-concave
kind: issue
title: Three public enums say convex or concave, and two private types are also called EdgeTurn
status: open
opened: 2026-12-26
priority: P4
cost: E
---

Found by the review of PR 11357.

Three public enums name the sides of a half turn:

- `geom_brep::Convexity` (`crates/geom-brep/src/dihedral.rs`), convex or
  concave: a crease's side.
- `topo::EdgeTurn` (`crates/topo/src/rest_facts.rs`), those two and
  smooth: what a selection asks of an edge.
- `editor_core::EdgeTurnTo` (`crates/editor-core/src/names/role.rs`),
  convex or concave: the crease past the vertex that a `RoleSeg::Turn`
  names. It is stored in names, so its serialized words are kept.

The last two stand side by side in `pncad::select`, and mean different
things by *turn*: how the faces meet at an edge, and where along an edge
that changes. `topo::RunTurn` (`crates/topo/src/crease_run.rs`) is the
second meaning too.

Two private types are also called `EdgeTurn`, and mean how far an edge
goes round an axis: the struct in `crates/geom-brep/src/props/closure.rs`
and `OffsetAxialRead::EdgeTurn` (`crates/topo/src/offset_axial.rs`).

## Owed

Whether `EdgeTurnTo` can hold a `Convexity`, and a name for what is left
that does not say *turn* in two senses.
