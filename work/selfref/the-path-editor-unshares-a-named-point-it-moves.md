---
id: the-path-editor-unshares-a-named-point-it-moves
kind: issue
title: The path editor gives a step its own point when it moves a named one that two steps read
status: open
opened: 2026-12-26
parent: a-profile-cannot-refer-to-its-own-earlier-parts
priority: P2
---

The path editor holds a step by the numbers in its fields, a named
point's written out in place (`crates/viewer/src/sketch.rs:896`,
`written_program`), and writes the whole program back. A point none of
whose coordinates moved keeps its variable
(`crates/viewer/src/session.rs:385`, `carry_unmoved`). One that moved is
written as a new unnamed point, so the step leaves the point that it
shared and the other readers stay where they were.

The same number written at the slot door moves the point for every
reader (`crates/editor-core/src/edit.rs`, `set_slot`). The two ways of
moving one number should do one thing: the editor should write the
coordinate at its slot, or say that it takes the step off the point.

Nothing in the viewer names a point yet (U6), so today only a document
written through the API shows it.
