---
id: pncad-py-quantity-richcmp-rederives-the-newtypes-comparison
kind: issue
title: py/quantity.rs __richcmp__ re-derives the quantity newtypes' IEEE comparison by hand instead of calling their PartialOrd
status: closed
closed: 2026-12-24
opened: 2026-12-05
priority: P3
cost: E
---


Found in review of PR 8479 (the façade audit). In `crates/pncad-py/src/py/quantity.rs`, the
macro's `__richcmp__` for `Length` / `Angle` compares the canonical floats with `partial_cmp`.
The comment there says it does this "exactly as the newtype's derived `PartialEq` and
`PartialOrd` compare it", and it maps a `None` ordering to `!=` alone. That is a second spelling
of the newtype's comparison. If the newtype's ordering changes (a total order, say, or a
signed-zero rule), Python keeps the old one and nothing goes red.

What fixing it is: compare the newtypes themselves (`self.0.partial_cmp(&rhs.0)`) so the rule has
one home, and drop the comment that restates it. `Count`'s `__richcmp__` already does this
through `cmp`.

## Closed

`__richcmp__` calls the newtypes' own `PartialOrd`.
