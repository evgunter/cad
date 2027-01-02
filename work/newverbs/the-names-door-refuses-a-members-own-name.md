---
id: the-names-door-refuses-a-members-own-name
kind: issue
title: The door that checks an edit's names refuses the name that a read of one member writes
status: open
opened: 2026-12-27
priority: P3
cost: E
---

`resolve::apply_with_names` (`crates/editor-core/src/resolve/mod.rs:2936`)
checks each name of an edit against the tables of the run, one body's or
one family's at a time (`lookup`). A family's table names a member's face
`Member { at, of }`, and a read of one member (`BodyRead::member`) selects
the same face by `of` alone. So the door refuses that name as
`NameUnresolvedInEvaluation`, though the edit door takes it and a measure
reads the face by it.

Seen with a family of two screws: a `Rebind` in the family's body to a
member's end cap, whose measure reads that cap. `DocEdit::Rebind` applied
alone repairs the measure.

No code in the crates calls the door today, only tests, so nobody meets
this. It should look a name up in the read that holds it (`read_in`,
`lookup_in`), member and all, or go.
