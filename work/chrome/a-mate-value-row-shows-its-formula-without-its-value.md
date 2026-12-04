---
id: a-mate-value-row-shows-its-formula-without-its-value
kind: issue
title: viewer: a placement's mate value rows show a driven formula without the value it reads
status: closed
opened: 2026-12-03
closed: 2026-12-04
pr: 8193
branch: chrome/mate-value-equation
priority: P1
cost: M
---

Found by the sweep of `a-driven-value-shows-its-number-without-its-expression`
(chrome/driven-shape). That row gave every slot field, profile step
argument and defined-variable field and line one shape,
`<name> = <expression> = <value>` (`props::Equation`). The mate tool's
value rows are a place expressions are allowed that it did not reach.

## What happens

The placement editor's value rows (`pane::create`, the loop over
`proposal.values` that calls `buffered_field`) and its offset row
(`mate_offset_row`) draw a text field seeded with
`matetool::value_text`: a named variable by its name, an expression as
written. A row driven by `w / 2` reads `x  w / 2` and nothing says what
it evaluates to. The `drops the … value …` advisory says the formula
the same way.

## Why it was not fixed with the rest

These rows are `buffered_field` text edits, not `value_field_ops`
number fields: what the field shows is the text being edited, so the
value cannot sit in the field's text the way a driven slot's tail
does. The row also holds no reading: the value would have to be
evaluated from the formula under the committed document, which the
proposal does not carry.

## What a fix looks like

Say the reading beside the field (`= 0.05 m`), or as the field's
hover, through `props::Equation`, with the value read from the formula
under the document the proposal was read from.
