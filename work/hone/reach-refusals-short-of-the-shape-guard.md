---
id: reach-refusals-short-of-the-shape-guard
kind: issue
title: reach: refusals the viewer draws that state no recourse, by the shape guard's census
status: open
opened: 2026-09-29
priority: P2
cost: M
---

(CHROME `refusal-residue`, from the shape guard's zero-recourse check.)

## What

`test_utils::refusal::problems` now flags a refusal that states no
recourse: no `Recourse:`, no "There is no way through" in either case,
and none of the shared unlabelled repairs (`BARE_RECOURSES`). The
standard (`work/chrome/error-and-check-text-overflows-its-region.md`,
"The standard a refusal is rewritten to") says the recourse is the
part never to drop, and where there is no way through the sentence
says so.

These rows, raised through the split stages (`crates/topo/src/splitting/`) and the chord join a split and a Boolean share (`crates/topo/src/chord_join.rs`), render with none. Each is admitted
by exact id, under the comment naming this file:

- `crates/editor-core/tests/refusal_concision_chains.rs`, `FILED_NO_RECOURSE`:
  its feature-tree rows.

Families: `Boolean`, `Split`.

## A label the shape guard reads as a stage prefix

`Split/Join/SectionInvariant` and `Boolean/Join/SectionInvariant` open
with `curved-section invariant at face FaceKey(…):`, admitted by
`FILED` (both rows are kernel-keyed, so the key itself stands).

## Repair shape

Rewrite each arm at its source to the standard: add the recourse the
raise site supports, or say "There is no way through" where none
exists (`geom_core::KERNEL_DEFECT_ENDING` and its siblings for a
kernel defect). Read the raise sites first: a recourse is a claim.
Then drop the row's entry. The lists carry a must-fire check
(`every_admission_admits_a_row_it_is_needed_for`, and the same check
in the edit and at-rest suites), so an entry left behind after the fix
goes red.

## A stage for a subject (CHROME fix pass, PR 3457)

The shape guard now reads a clause whose subject is a stage — a gerund
with a wrapper verb, `<doing something> refused:` — as a label. These
are admitted by exact row and label in
`refusal_concision_chains.rs` `FILED`:

- `Split/Reduce/CrossingInsertion`: "inserting the plane crossing on
  edge EdgeKey(…) (endpoints …) refused:" (`topo/src/splitting/mod.rs`).

## Note (2026-10-26, easy-fixes lane)

`Boolean/Join/Section` and `Split/Join/Section` are fixed at their source and left `FILED_NO_RECOURSE`. Their rendered source, `geom_brep::SectionError::WrongLane`, now ends in `ssi.rs`'s `WRONG_LANE_RECOURSE` (`germtail/section-wrong-lane-ends-in-a-tag`). That leaves 22 of the 24.

## Read 2026-12-26 (nothing run)

`FILED_NO_RECOURSE` (`crates/editor-core/tests/refusal_concision_chains.rs`)
now names 16 rows under this file, not 22, from 11 source arms:

- the join's five, each listed for `Boolean` and `Split`: `Corrupt`,
  `CutInvariant`, `SectionInvariant`, `SectionLoopMixed`,
  `UnpairedLooseEnds`;
- the split's `Reduce` six: `ConsecutiveOnSectors`, `StaleVertex`,
  `LoneVertex`, `NoCarrierAtVertex`, `UnrecordedSide`, `UncoveredFace`.

`SectionInvariant` still writes "curved-section invariant at face ..: {what}"
with no ending (`chord_join.rs`). A neighbour in `splitting/mod.rs`,
`LineageRow`, already ends in `geom_core::KERNEL_DEFECT_ENDING`.
