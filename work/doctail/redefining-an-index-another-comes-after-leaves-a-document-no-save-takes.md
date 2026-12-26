---
id: redefining-an-index-another-comes-after-leaves-a-document-no-save-takes
kind: issue
title: Redefining an index as a plain count while another index comes after it lands, and leaves a document that save refuses
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by reading; not run.

Over `{i in 0..2, j in 0..2: ...}`, `j` is seated `IndexSeat::After(i)`.
`DefineVar i := 3`, free or defined, keeps `i`'s kind (`Count`), so the arm
(`crates/editor-core/src/edit.rs`, `DocEdit::DefineVar`) writes it. `j` now
comes after a variable that is no index, and `index_seat_fault`
(`crates/editor-core/src/persist/check.rs:898`) refuses the document at save and
load as `IndexSeat { AfterNoIndex }`. `yields_door` asks the edited document
only for the yield rules, which `index_seat_fault` says every edit's door asks
too; the rule on `After` is asked only where an `after` is written
(`lower_decl`, `IndexFault::AfterNoIndex`).

`Doc::index_after` already answers the question: the arm can refuse where the
held definition is an index, the new one is not, and `index_after(id)` is some
variable, naming it. Deleting `i` reaches the same state, and
[deleting a named variable](deleting-a-named-variable-can-leave-a-document-no-save-takes.md)
has that one.

## Beside it, at the load door

A file can hold an `Index` whose `count` expression is itself no count (a
length, say). The edit door refuses it (`IndexFault::CountNotCount`). The load
does not: `Index`'s `Deserialize` takes any expression, and `Var::kind_holds`
(`crates/editor-core/src/var.rs:1093`) calls every index a `Count`. It then
refuses only at evaluation (`eval_count`, `ContinuousExprInCountEval`), so
nothing wrong is built. The check belongs beside `kind_holds` in
`first_var_fault` (`persist/check.rs:831`).
