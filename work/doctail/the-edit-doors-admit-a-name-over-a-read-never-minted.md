---
id: the-edit-doors-admit-a-name-over-a-read-never-minted
kind: issue
title: The edit doors admit a name carrying a read the document never minted, and the save door then refuses the document
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by reading, and not run.

A name carries two kinds of id beside its node: the profile steps it
spells, and the reads that its `From` segments carry
(`StableName::spelled_outside`, `SpelledIds::reads`,
`crates/editor-core/src/names/role.rs:2696`). The load and save doors
hold both to the mint log: `NameReadNotMinted` for a read and
`NameStepNotMinted` for a step
(`crates/editor-core/src/persist/check.rs`, the pass over
`name_carriers`, `:2616` and `:2632`).

The edit doors hold only the steps. `check_written_name`
(`crates/editor-core/src/edit.rs:8380`) asks that the name's node is
live and then calls `check_name_steps` (`:7875`), which reads
`spells(name).steps()` and never `.reads`. The `Rebind` arm (`:11420`)
makes the same two checks. Nothing in `edit.rs` or `resolve/` reads
`SpelledIds::reads`.

`check_name_steps`' own doc gives the intent: "so a document this door
accepts is one the load door reads back". For a read that does not hold.

**The state that shows it.** A selection of a face of a live union `U`,
by the name `[U: From { read: r, of: .. }]`, where `r` is a variable id
that this document never minted: a name carried from another branch of
the document in which `U` has one more member, for example. By the code
the edit is admitted, the reference then resolves to nothing at
evaluation, and `persist::save` refuses with
`SnapshotError::NameReadNotMinted`. So the author learns of it at the
save, and the refusal is not of the edit that caused it.

## Owed

Ask the reads where the steps are asked, with a refusal beside
`EditError::NameStepNeverMinted` (a deleted variable's read was minted,
and stays legal, as at load). Test it through an edit and through
`Rebind`, each beside the same name over a minted read.

`a_stored_name_carrying_a_read_the_document_never_minted_refuses_at_load`
(`crates/editor-core/tests/dm4_reads_key_booleans.rs`) pins the load
half only. The same gap in roles is
[its neighbour](a-name-door-admits-a-piece-role-its-steps-verb-never-draws.md).
