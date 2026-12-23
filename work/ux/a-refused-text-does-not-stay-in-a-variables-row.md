---
id: a-refused-text-does-not-stay-in-a-variables-row
kind: issue
title: text refused in a variable's own row is dropped and its reason goes to the status line, where every value field keeps both
status: closed
opened: 2026-12-23
priority: P3
cost: E
closed: 2026-12-23
pr: 10092
branch: ux/variable-offer
---

## Finding

`crates/viewer/README.md` ("Text that is refused stays in the field, with
the reason under it") holds for a value field and a profile's argument.
A variable's own row does not do it: `zz` typed over `t = 0.01` puts back
`t = 0.01`, and the reason is on the status line only. The refused text is
kept by slot alone (`Drafts::expr_target`,
`crates/viewer/src/drafts.rs`, and `retype_draft`,
`crates/viewer/src/frame.rs`).

Where the text named a variable the document does not hold, the offer to
make it keeps the text, so taking the offer enters it. Every other refusal
costs the person what they typed. The placement editor's value and offset
fields do the same, and are in
`the-placement-editors-fields-take-no-bare-number-and-do-not-select-on-a-click`.

## What would close it

The variable's row holding its refused text as a value field does, with
the reason under it and Escape putting the value back.

## Closed (2026-12-23)

PR 10092. The row holds the text it refused with the reason under it, and Escape puts the value back.
