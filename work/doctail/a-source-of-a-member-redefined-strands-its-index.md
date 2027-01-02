---
id: a-source-of-a-member-redefined-strands-its-index
kind: issue
title: Redefining a source of one member of a family (S = xs[1]) refuses, since the index it was written with is left with no reader
status: closed
closed: 2026-12-26
pr: 11500
opened: 2026-12-26
priority: P3
cost: E
---

Found in PR 11500, by a flatten whose recorded `DefineVar` did this.

`S` is a named source of one member, `S = xs[1]`. The member's index `1` is an
anonymous variable that only `S`'s definition reads. `DefineVar S := C`, with
`C` another body, replaces the definition and drops nothing
(`crates/editor-core/src/edit.rs`, the `DocEdit::DefineVar` arm), so the index
has no reader, and the check on the whole document refuses the edit: "redefining
S so would leave what reads it holding what no document holds". The recourse it
gives, to redefine `S` as another read, is what was asked.

**Wanted:** the arm drops the anonymous variables that only the replaced
definition read, as a node's deletion does (`Doc::unread_anonymous_vars`).

## Closed

The edit door already dropped them, after the check on the whole document had
refused. `check_source_readers` (`crates/editor-core/src/edit.rs`) now asks that
check without them. `body_by_seat` writes a named source over a named source of
one member, or of a pick, as a read of that source.
