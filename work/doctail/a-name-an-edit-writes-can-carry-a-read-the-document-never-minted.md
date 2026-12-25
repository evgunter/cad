---
id: a-name-an-edit-writes-can-carry-a-read-the-document-never-minted
kind: issue
title: The name-writing doors admit a name that carries a read the document never minted, and save then refuses the document
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by reading; not run.

A name spells reads as well as steps (`RoleSeg::From { read, of }`). The load
holds both to the mint log (`crates/editor-core/src/persist/check.rs:2597`):
a read the log lacks is `NameReadNotMinted`, a step it lacks is
`NameStepNotMinted`. `save` runs the same check.

The edit doors hold a written name to half of that. `check_written_name`
(`crates/editor-core/src/edit.rs:8380`) asks that the name's node is live and,
through `check_name_steps` (`edit.rs:7875`), that its steps are minted. Neither
looks at `SpelledIds::reads`. `Rebind`'s check of `to` is the same.

So with a live union `u` and a minted face name `f`, a `SetAppearance` in `u`'s
body of the name `From { read: <an id no log holds>, of: f }` lands, and so does
a selection or a `Rebind` target that holds it. The next save refuses. A script
that hand-builds a name or carries one over from another document gets there;
names read from an evaluation of this document do not.

`a_stored_name_carrying_a_read_the_document_never_minted_refuses_at_load`
(`crates/editor-core/tests/dm4_reads_key_booleans.rs`) pins the load half only.

The fix is one more question in `check_name_steps`, of `reads` against
`read.mint().has_var`, with a refusal of its own beside
`EditError::NameStepNeverMinted`. The gap in roles is
[its neighbour](a-name-door-admits-a-piece-role-its-steps-verb-never-draws.md).
