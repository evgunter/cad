---
id: five-creations-leave-the-selection-on-what-they-read
kind: issue
title: a boolean, a pattern, a fillet or chamfer, a projection and an assertion do not select the node they make, so its values are not what the pane opens on
status: closed
opened: 2026-12-22
priority: P1
cost: E
refs: [the-properties-pane-edits-a-tool-and-a-node-at-once]
branch: ux/one-reader
pr: 9815
closed: 2026-12-23
---

## Finding

The README's "A create gesture commits the node" says the gesture
"inserts the node with default values and selects the node its noun
names (the pattern, not the pattern's placement)".
`SessionOp::selects_what_it_makes` (`crates/viewer/src/session/op.rs`
2164) answers false for `AddBoolean`, `AddPattern`, `AddFusedPattern`,
`AddFillet`, `AddChamfer`, `AddPart` and `AddAssertion`. Their comment is
"a creation whose gesture keeps the selection where it was", which is no
rule the README gives.

So after **Commit blend** the pane shows the body the edges were picked
on. The blend's size is meant to be focused on its row, for the person to
type over (`Drafts::slot_focus`), but `Drafts::sync_profile_edit` lets go
of a focus whose node is not the selected one.

Found by a designer weighing
`the-properties-pane-edits-a-tool-and-a-node-at-once`, read from the code
and not driven.

## Owed

Every create gesture selects the node its noun names. `AddInstance` and
`Place` are to be read too: the pattern's own placement is not its noun,
and the Place tool opens its editor on what it made. `AssertQuieting`
answers a finding and is no create gesture, so it keeps the selection;
`AssertSolids` is the assertion tool's own commit, so it selects what it
made. A test over every creation, so that
a new one is sorted by the rule and not by a list.
