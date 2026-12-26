---
id: a-mate-sides-docs-name-a-retired-select-kind
kind: issue
title: head_of's doc names the retired SelectKind refusal, and its kind check is now a backstop
status: open
opened: 2026-10-17
priority: P4
cost: C
---

`NodeErrorKind::SelectKind` was deleted when a selection's kind check moved to
the edit and load doors (`SelectionFault::Kind`). One doc still names it:
`head_of`'s, in `crates/editor-core/src/mate/member.rs` ("the read's
`UnresolvedRead`, the selection's `SelectKind`"). It is not a rustdoc link, so
nothing fails.

A saved mate side whose selection names something other than a face refuses at
load (`edit_one_predicate::a_saved_mate_side_that_is_not_a_face_refuses_at_load`),
and the edit door refuses one at the seat. So `head_of`'s own `name.kind` check
is a backstop that no stored document reaches.

**Owed:** drop `SelectKind` from the doc, and say that the kind arm is a
backstop, or remove it.
