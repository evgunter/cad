---
id: a-node-failure-carries-its-site-as-stable-names
kind: issue
title: a node's failure carries no site the picture can light: the evaluator wraps BooleanError bare and keeps Blend's edge as a one-off
status: open
opened: 2026-11-30
priority: P1
cost: M
parent: a-failed-boolean-hides-its-operands-and-marks-no-failure-site
---


Evaluator half of the failed-boolean site (Ev, PR 7761). The evaluator
wraps a boolean's error bare (`NodeErrorKind::Boolean`), while `Blend`
carries a one-off `edge: Option<StableName>` that silently drops a name
the table does not hold. Wanted: one uniform site on the node-error type
for every node that reads a body — stable names (plus the kernel's
optional point) — replacing Blend's `edge`; a name that cannot be
translated is said, not dropped. Translation: operand A/B and pairwise
judgement members map to members; a fold step's accumulated-body key is
read back through the fold's name table (`acc_table` in `fold_members`,
`eval/wire.rs`) to the member faces it descends from; a new intersection
edge becomes its two member faces. Needs `nary_refused` to stop
discarding `NaryRefusal::{Judgement { a, b }, Hull { member }, Step {
member }}` (a defect in its own right).

Ground: `crates/editor-core/src/eval/` is claimed by BORDERS, TALLY and
others; this row sits here as the blocker of VGEOM's P1. Announce on the
owners' logs before landing.

## Unblocked (2026-11-30)

The kernel accessor landed with `vgeom/boolean-site`:
`topo::BooleanError::site()` and `topo::NaryRefusal::site()`, entries
`topo::SiteEntry { side, key, point }`. A key may be one the run
minted (see `cleavetail/a-refusal-citing-a-minted-vertex-names-nothing-its-input-holds`),
and a key may be any `EntityId` (a shell, solid, loop or half-edge
as well as a face, edge or vertex); each needs a translation, or a
said "not named". A subtract by a resting tool's material refuses in
the tool's keys (`vgeom/resting-tool-site`); a cell of its material
that is several of the tool's, or none, is cited by the null key,
which names nothing: say it, as any key that does not resolve.
