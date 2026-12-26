---
id: an-offer-button-names-a-variable-unlike-every-other-viewer-surface
kind: issue
title: An offer button names an anonymous variable by the slot reading it, where every other viewer surface speaks its SpokenVar tag
status: closed
opened: 2026-11-02
priority: P4
cost: E
branch: embedsmooth/quick-smallwords
closed: 2026-12-26
pr: 11447
---

Filed by the REFS orchestrator (2026-11-02) from PR 4247's stated
follow-up, which was never given a file.

`props::variable_label` (`crates/viewer/src/props.rs`) names an
unnamed variable by the first slot that reads it ("the distance of
Extrude …", VR2's wording), and the offer's buttons use it. Every other
viewer surface speaks an unnamed variable by its `SpokenVar` tag
(`Refusal::DrivenByExpression`'s `variables`, `SlotDriver::Expression`,
the variable rows' `label`). One variable therefore reads two ways in
one panel. Pick one spelling and route both through it.

## Closed

VR2 picks the spelling: an unnamed variable reads as its reader. The
offer's button and drawn sentences already said it so, and the tag was
gone. `nodes::mention_in` now says it so for plain sentences over a
document too, through `props::variable_label`. With no document at hand,
and where a variable is spelled directly by `nodes::spelled_var` (an
unnamed index's row), it is still "an unnamed variable".
