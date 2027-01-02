---
id: re-pointing-a-mated-placements-source-leaves-a-document-no-save-takes
kind: issue
title: Re-pointing the source of a placement that holds a mate lands, and leaves a document that save refuses
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by reading; not run.

A placement of `b` holds a mate whose `on` side selects a face of its source.
`SetParam` at its `Source` seat with a source of another body `c` goes through
`set_operand` (`crates/editor-core/src/edit.rs:8606`) and `write_reads`
(`edit.rs:8767`). That moves the source read and nothing else: the `on` side
still selects in the old source, so it reads `b`'s operation.

The load asks every mate that its `on` read the placement's own copy
(`admit_mate`, `on_reads_the_copy`, `crates/editor-core/src/mate/solve.rs:1483`,
asked at `crates/editor-core/src/persist/check.rs:2579`), and `save` runs the
same check. It refuses `SnapshotError::MateRefused { NotOnTheCopy }`, whose own
doc says that a file holding one is corrupt. The slot door asks that admission
only where the seat written is a constraint's own (`Side`, `Along`, `About`;
the `SetParam` arm, `edit.rs:11055`), and never at `Source`.

The random-edit row `random_edits_leave_exactly_the_read_variables`
(`crates/editor-core/tests/review_10254_unread.rs`) draws `SetParam` at any
operand, but it counts a refused save in a tally that it prints and does not
assert. Its printout may already show this one.

The other door that moves a placement's source does ask. `DefineVar` of a
`Source` runs the load's whole check on what it would leave
(`check_source_readers`, `edit.rs:8193`), and refuses
`EditError::SourceReaderRefused`.

Either the door refuses the re-point, naming the mate, or it carries the `on`
selection over to the new source and reports what that strands. The second is
the re-authoring that
[inline and flatten](inline-and-flatten-redefine-a-placements-source-where-split-rewrites-it-with-the-seat.md)
owe too. Done when a test re-points a mated placement's source and then saves
what landed, or pins the refusal.
