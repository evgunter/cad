---
id: the-tour-lofts-between-unlike-sections
kind: unit
title: Every loft in the tour matches its sections in order: no scene uses LoftMatch::Wrap or Struts
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). Going from a square to a round section is what a person most often lofts for (a hood, a hopper, a duct adapter), and the tour only lofts between sections of one kind. `LoftMatch::Wrap` and `LoftMatch::Struts` (`crates/sweep/src/strut.rs`) are used by no scene.

A square-to-round transition is a stop of its own, or a body of `lofts`.

## Read 2026-12-26 (nothing run)

Checked: the tour passes `LoftMatch::InOrder` at each of its loft calls found (`demos/tour/src/lily.rs`, `demos/tour/src/skinned.rs`), and a search of `demos/` finds no `Wrap` or `Struts`. The viewer already writes both (`crates/viewer/src/loftmatch.rs`, `crates/viewer/src/pane/loft.rs`), so the document carries them.
Next step: a scene can sit beside the lofts of `skinned.rs`, whose calls take the match as an argument. Whether a square to a circle builds was not checked.
