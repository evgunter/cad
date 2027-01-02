---
id: the-path-editor-unshares-a-named-point-it-moves
kind: issue
title: The path editor gives a step its own point when it moves a named one
status: open
opened: 2026-12-26
parent: a-profile-cannot-refer-to-its-own-earlier-parts
priority: P2
---

The path editor holds a step by the numbers in its fields, a named
point's written out in place (`crates/viewer/src/sketch.rs`,
`written_program`), and writes the whole program back. A point none of
whose coordinates moved keeps its variable
(`crates/viewer/src/session.rs`, `carry_unmoved`). One that moved, in one
coordinate or in both, is written as a new unnamed point: the step leaves
the named one, which stays where it was with its numbers, and so do its
other readers. That is so where the step was the point's one reader too.
A coordinate that did not move still reads the named length it read.
`a_step_moved_off_a_named_point_leaves_it_where_it_was`
(`crates/viewer/tests/profile_edit.rs`) holds this.

The same number written at the slot door moves the point for every
reader (`crates/editor-core/src/edit.rs`, `set_slot`). The two ways of
moving one number should do one thing: the editor should write the
coordinate at its slot, or say that it takes the step off the point.

Nothing in the viewer names a point yet (U6), so today only a document
written through the API shows it.
