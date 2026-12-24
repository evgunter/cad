---
id: a-count-field-cuts-the-fraction-off-what-is-typed
kind: issue
title: 2.5 typed in a count's field writes 2 and says nothing
status: closed
opened: 2026-12-23
priority: P2
cost: E
branch: ux/measure-faces
pr: 10145
closed: 2026-12-23
---

## Finding

Found by the review of PR 10088, on a `solids` requirement: `2.5` typed
in the bound's field writes `2`, with no word said. "At least 2.5 solids"
is then a requirement that nobody asked for.

`SlotValue::of` (`crates/viewer/src/props.rs`) makes a count of a typed
number with `value as i64`, which drops the fraction. It refuses a number
that is not finite, or that no `i64` holds. Every count field goes
through it (`value_field_ops`, `crates/viewer/src/widgets.rs`): a count
variable's, an index's, a loft's degree and a `solids` bound.

## What is owed

The fraction refused in words ("a count is a whole number"), and the text
left in its field with the reason under it (`crates/viewer/README.md`,
"Text that is refused stays in the field"). The field keeps refused text
for a node's slot alone (`Drafts::expr_target`), and a variable's row has
no such place yet, which is why this is more than a line.

## Closed (2026-12-23)

PR 10145. A fraction typed at a count of the document stays in its field with the reason. The counts of a form still cut: `a-count-in-a-form-cuts-its-fraction`.
