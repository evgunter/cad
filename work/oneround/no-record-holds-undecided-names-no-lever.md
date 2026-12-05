---
id: no-record-holds-undecided-names-no-lever
kind: issue
title: NoRecordHolds with undecided: true names no lever, and its recourse sends the user to move faces that may never meet
status: open
opened: 2026-12-05
priority: P2
cost: E
---

Found on 2026-12-05 by the lane building `one-record-per-set-of-faces-is-built` (PR 8330). D10: an in-band refusal names the coincidence decision's lever.

## The defect

`BooleanError::NoRecordHolds { faces, undecided: true }` (`crates/topo/src/boolean/mod.rs`, the variant and its `Display` arm) is raised where no candidate record of a set holds. It is `undecided: true` where a candidate was passed over on readings in band and not ruled out by a definite one.

- It names no lever: not which face read in band against which record, nor on what margin.
- Its recourse reads "bring the faces onto one surface, or apart past ε_input". It sends the user to move faces that may never meet. In the walled body the set chains through B's bottom, which touches each long top along an edge only. Measured in `the-glue-doors-pairs-come-from-box-overlap-so-what-is-held-depends-on-the-frame`'s turned pose, the two chained faces are 0.2 apart.

## Fix

The refusal carries the reading that ruled the candidate out undecided (the face, the candidate record, the margin), as every other in-band refusal names its lever. Its recourse names that face against that record. The wording waits on PR 8351's answer on what a set is: the recourse changes with it.
