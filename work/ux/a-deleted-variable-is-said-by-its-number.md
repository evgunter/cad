---
id: a-deleted-variable-is-said-by-its-number
kind: issue
title: a formula that reads a deleted variable is refused by the variable's number, where the person knew it by a name
status: open
opened: 2026-12-23
priority: P3
cost: E
---


## Finding

Delete a variable that a profile's corner reads. The profile's status says
"variable 12 has no binding in the evaluation environment — it was
deleted, or never declared here", with the variable's number, which is on
no surface a person has seen. `EvalError::UnresolvedVar` is spoken by
`Speaker::var_as` (`crates/editor-core/src/expr.rs`, the arm in
`impl Say for EvalError`), which has the number alone once the document
no longer declares the variable.

## Wanted

The name the variable had. The document keeps none for it after the
delete, so this needs either the name kept with the formulas that still
read it, or the delete's own maintenance to say what it strands.

## Why P3

The refusal names the slot that reads the variable, so the read can be
found and written over.
