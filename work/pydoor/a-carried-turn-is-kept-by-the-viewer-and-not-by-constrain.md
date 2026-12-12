---
id: a-carried-turn-is-kept-by-the-viewer-and-not-by-constrain
kind: issue
title: A loaded turn carried onto a new freedom is kept by the viewer's placement editor and not by Recording::constrain, so one gesture writes two bundles
status: open
opened: 2026-12-06
priority: P3
cost: M
---


Filed by PYDOOR's seat lane (the fix pass on PR 8503), from its review.

**What it does.** The viewer's placement editor (`proposal`, `crates/viewer/src/placement.rs`) carries a loaded turn onto the new freedom's turn where the kernel states the two as one rotation about one line (`carried_turn`, through `mate::seat::loaded_chain_turn` and `mate::spin_as_chain_turn`). `Recording::constrain` (`crates/editor-core/src/edit.rs`, `rebundle_by_geometry` and `reread_seated`) has no such rule. A value whose chart changed is measured again where the copy stands (`mate::seat::keeps_as_written`).

So one gesture writes two bundles. Adding a chart mate to a placement that holds a named turn gives:

- in the viewer, the turn carried, as `s·v + q·¼`;
- through `constrain` (and Python's `Doc.constrain`), the loaded turn dropped where its freedom goes (`Maintenance::ValueDropped`), and the new freedom's turn read where the copy stands.

**Why it is P3.** Both land the copy where the seat stands it. Only the spelling of the turn's value differs.

**Owed.** `constrain` owns the keep rule, as a seat step the viewer calls, or refuses to carry a turn deliberately, and the viewer follows.
