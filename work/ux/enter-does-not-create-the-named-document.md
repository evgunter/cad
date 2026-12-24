---
id: enter-does-not-create-the-named-document
kind: issue
title: in New…, Enter in the document name field does nothing
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/variable-offer
closed: 2026-12-23
pr: 10092
---


## Finding

Driven at 1280×800 on main `0561d22df` (exploratory drive 3), from a fresh start each time, and replayed with the same result on `4e28e7d0e`.

```text
window 1280 800
click "New…"
settle
type "bracket"
key Enter
settle
dump
```

The field has the keyboard when the form opens, and Enter lands every other
typed value. Here the form stays as it was, with nothing said, until
`Create document` is pressed. `new_document_form` in
`crates/viewer/src/app.rs` commits on the button alone.

## Closed (2026-12-23)

PR 10092. Enter creates the document, and Enter in the name field of `New variable…` creates the variable.
