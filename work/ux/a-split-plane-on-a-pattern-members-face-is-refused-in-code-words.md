---
id: a-split-plane-on-a-pattern-members-face-is-refused-in-code-words
kind: issue
title: a face of a patterned body picked as a split's or a mirror's plane is refused with 'reads an unnamed variable, which is a list of bodies', and points at a binder no control writes
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

Found by the `ux/combine-offers` lane. Pick a body and then, for the
split's or the mirror's plane, a flat face of one member of a pattern.
The panel withholds the commit and says "reads an unnamed variable, which
is a list of bodies, where it takes a body. Recourse: write a binder,
`{k in an unnamed variable: ...}`"
(`every_other_creation_of_the_menu_is_withheld_where_the_door_refuses_it`,
`crates/viewer/tests/combine_offers.rs`, meets it at "split family by a
member's face").

Two things are wrong with it for a person:

- the words are the recipe language's: they name the family as "an unnamed
  variable", and tell the person to write text that no control takes (G4);
- the pick named one member's face, and what is read is the whole family.

`the-split-mirror-and-pattern-seats-read-a-picked-members-whole-family`
(DOORS) is the same reading at the body's seat. This is the plane's.

## Read 2026-12-26 (nothing run)

Is one member's face always read as the whole family? Not by the code. `tool_plane` goes through
`picked_body` to `picked_selection` (`crates/viewer/src/session.rs`), which reads a face by the name
that the family's own table holds as one member (`BodyRead::member`), and reads the whole family only
where the table does not hold the name (the copied body's own name for it).
The test's face is of the second sort: it is built by hand, node `family` with the name `cap(repeated,
..)` of the body that the pattern repeats (`crates/viewer/tests/combine_offers.rs`). The doc of
`read_selection` says that a drawn member's entities go by the family's names, so a face clicked in
the viewport likely takes the member branch and does not meet this refusal.
Next step: drive the pick from the picture, or give the test a name out of the family's table. If
that one is accepted, what is left here is the wording of the refusal, which is written at the
`write a binder` text of `crates/editor-core/src/edit.rs`.
