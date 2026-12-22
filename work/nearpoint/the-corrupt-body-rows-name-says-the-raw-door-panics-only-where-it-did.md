---
id: the-corrupt-body-rows-name-says-the-raw-door-panics-only-where-it-did
kind: issue
title: The corrupt-body row's name says the raw door panics only where it always did, but the shell reference now reads one more half-edge
status: open
opened: 2026-12-19
priority: P4
cost: C
---


Found by the review of PR 9529 (`nearpoint/closed-loops`).

`crates/sweep/tests/the_door_reads_seam_regions_as_tier_3_does.rs:592`,
`a_corrupt_body_does_not_finish_and_the_raw_door_panics_only_where_it_did`,
admits the removals on which the raw door panics before any seam is
read. PR 9529 reads each shell about whichever end of its first face's
first half-edge is least by its coordinates (`face_reference` in
`crates/topo/src/props.rs`), which reads the half-edge after it to find
that end and both ends' points, so the row now admits nine removals, two
of them new: the half-edge after `25v1` and `25v1`'s end vertex. The
row's doc says so, but its name still says the door panics only where
it always did.

The name is cited by two embedwalk rows
(`work/embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate.md`,
`work/embedwalk/two-lunes-of-one-balls-sphere-sharing-meridians-and-a-pole-spend-the-pair-budget.md`),
so a rename should update those citations with it. A name such as
`a_corrupt_body_does_not_finish_and_the_raw_door_panics_only_before_any_seam`
says what the row checks.
