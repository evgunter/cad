---
id: a-screws-body-cannot-be-written-by-its-length
kind: issue
title: A screw says how many turns it makes and never how long it is, so the length of a thread cannot be written
status: closed
opened: 2026-12-27
priority: P1
cost: E
closed: 2026-12-27
pr: 11899
branch: newverbs/screw-by-length
---

`SweepMotion::Screw` (`crates/editor-core/src/node.rs`) held a climb and a
number of turns. People state a thread by its length ("M6, 15 mm deep"), and
no formula gives the turns from it: a quotient's divisor is a scalar
(`crates/editor-core/src/expr.rs`), so 15 mm over a climb cannot be written.

`a-thread-is-written-by-its-standard-size` needs it, since its call takes a
length and the pitch follows the size.

## Closed

How far a screw goes is a family of two forms (`docs/DESIGN.md`
`[recipe.forms]`), `ScrewExtent::Turns` and `ScrewExtent::Length`, in the
kernel, the document and Python (`SweepMotion.screw(..., length=...)`). The
kernel lowers both to the height that the body rises, so a length is the
body's own to the last bit and the turns are never worked out from it. A
length that is not positive refuses as `ScrewSweepError::NoLength`.
