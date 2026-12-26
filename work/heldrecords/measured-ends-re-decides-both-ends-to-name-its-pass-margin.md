---
id: measured-ends-re-decides-both-ends-to-name-its-pass-margin
kind: issue
title: edge_nurbs::measured_ends decides each end twice: once in its identity, again detached to name the pass's margin
status: closed
opened: 2026-12-06
priority: P4
cost: M
closed: 2026-12-24
---


Filed by HELDRECORDS' `stack-land` lane on PR 7481's review (S4),
2026-12-06.

`crates/geom-brep/src/edge_nurbs.rs` `measured_ends` decides each end's
distance inside its identity (`crate::ladder::climb`). On a pass it then
decides both ends again, detached, to take the worse of their two Zero
margins for `Within { margin }` (PR 7481). Its miss branch already
re-decides the same way to name the larger miss. Each end is decided
twice. The climb's `Passes` rung could carry the end's `Decided` instead,
so one reading serves both the verdict and the margin.

Re-banded P2 → P4 (2026-12-24, tracker clean-up): the second read is detached and changes no answer, so this is duplicated work, not a defect.

Closed (2026-12-24) by `a-line-and-a-plane-are-asked-at-the-lines-ends-and-nowhere-else`:
`measured_ends` is gone. Each end is read once, by
`within_band.rs`'s `End::read`, and its margin comes with its answer.
