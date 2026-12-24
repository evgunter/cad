---
id: a-rows-red-if-clause-names-a-failure-it-never-produced
kind: issue
title: rows whose doc says Red if X, where X was never produced, so the row guards nothing it names
status: closed
opened: 2026-12-06
closed: 2026-12-24
priority: P3
cost: M
---



## Finding

Found by the review of `embed/conic-run` (PR 8394, 2026-12-06). The
unit's negative body row, then
`split_section_rings::a_block_through_a_seam_corners_section_face_beside_its_arc_never_holds`,
said "Red if the pair across the arc is levered past what the faces
support". The review measured it green with every kept run read a
thousand times too long: its crossing is the block against the
section face, found by its own witness, and it never asks the lever
it named. The row now says what it measures and asserts `Crosses`
(`…_reads_its_crossing`).

A "Red if X" clause is a claim about a mutant. Where X was never
built and run, the claim is unchecked, and the row reads as a guard it
is not.

## What a fix needs

Audit the "never holds" and "never reads embedded" rows this program
added beside certifying arms (the `self_intersection_proves_injectivity`
suite and the rows beside each departure, carrier and corner arm): for
each, build the mutant its "Red if" names and run the row under it.
Where it stays green, either rewrite the clause to what the row
measures or build a row the mutant reaches, and file what has no such
row.

## Closed (2026-12-24, tracker clean-up): merged into `grafted-copy-crossing-pins-find-their-witness-before-any-cell-is-signed`

`grafted-copy-crossing-pins-find-their-witness-before-any-cell-is-signed` now carries this finding, its evidence and what its fix needs.
