---
id: a-union-of-a-part-that-overlaps-itself-calls-it-a-kernel-defect
kind: issue
title: A union of a part whose own blocks overlap refuses as a kernel defect, and names neither the part nor its overlap
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## What

A part's product is `a ⊔ b`, two blocks that overlap by 0.05. The part
builds, and its at-rest check reports the overlap. A host that unions the
part's copy with a block 50 m away refuses at the union:

> the Boolean op refused: the result could not be sorted into solids: a
> shell of the body stands inside another piece's material with no cavity
> between, so their material overlaps. There is no way through: this is a
> kernel defect or a damaged file; report it

It is neither. The operand overlaps itself, which the part reports, and
the way through is to fix the part. The words are `PieceSortError`'s
(`crates/topo/src/pieces.rs:203`, `Overlapping`).

The host's at-rest check cannot say it either: with the union as the
product it answers `Product { refusal: Failed { node } }` and gives no
findings, the part's included.

A cut of the same copy builds, and reports the overlap.

Found by `a_parts_finding_is_reported_once_whichever_nodes_read_its_instance`
(`crates/editor-core/tests/a_space_other_than_the_world_is_checked.rs`),
which reads that part by no union for this reason. Not looked at: whether a
union of a `⊔` that overlaps itself in one document says the same.

## Done when

A row: the union above refuses with words that name the operand and its
own overlap, and a way through that the author can take, or it builds and
the overlap is reported once.
