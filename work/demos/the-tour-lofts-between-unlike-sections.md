---
id: the-tour-lofts-between-unlike-sections
kind: unit
title: Every loft in the tour matches its sections in order: no scene uses LoftMatch::Wrap or Struts
status: closed
opened: 2026-12-26
closed: 2026-12-26
priority: P1
cost: M
pr: 11542
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). Going from a square to a round section is what a person most often lofts for (a hood, a hopper, a duct adapter), and the tour only lofts between sections of one kind. `LoftMatch::Wrap` and `LoftMatch::Struts` (`crates/sweep/src/strut.rs`) are used by no scene.

A square-to-round transition is a stop of its own, or a body of `lofts`.

## Read 2026-12-26 (nothing run)

Checked: the tour passes `LoftMatch::InOrder` at each of its loft calls found (`demos/tour/src/lily.rs`, `demos/tour/src/skinned.rs`), and a search of `demos/` finds no `Wrap` or `Struts`. The viewer already writes both (`crates/viewer/src/loftmatch.rs`, `crates/viewer/src/pane/loft.rs`), so the document carries them.
Next step: a scene can sit beside the lofts of `skinned.rs`, whose calls take the match as an argument. Whether a square to a circle builds was not checked.

## Closed

2026-12-26. `duct_adapter` (`demos/tour/src/adapter.rs`) is a stop of its
own: a 100 mm square duct joined to an 80 mm round pipe, its bore 3 mm in and
open at both ends, one `Node::Loft` through four holed sections by
`LoftMatch::Wrap`, held to the volume of the hulls and prisms that it is.
Not a body of `lofts`, which is one section stack three ways, at one camera
and one scale.

`LoftMatch::Struts` stays in no scene. It lists by hand the seams that `wrap`
reads off the outlines, so a scene for it wants a part whose seams have to
stand somewhere else.

The wall was tried first as `Node::Shell` of the solid loft, which refuses
(`work/shell/offset-derive-meets-an-undefined-normal-at-a-collapsed-side.md`,
wall 1 of the scene).
