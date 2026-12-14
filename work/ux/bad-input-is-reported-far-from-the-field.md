---
id: bad-input-is-reported-far-from-the-field
kind: issue
title: an unparsable value is reported in the toolbar in parser words, the field keeps the bad text, and Escape does not revert it
status: closed
opened: 2026-12-11
priority: P2
cost: M
closed: 2026-12-14
pr: 9033
branch: ux/editing
---

## Finding

Driven: typed `5 inches` into the extrude distance. The message appears
in the toolbar's second row, far from the field: "the expression did not
parse: parse: byte 2: "inches" is not a unit symbol, and an identifier
directly after a number means nothing else in this grammar — the unit
table is closed". It does not list the accepted units. The field keeps
`= 5 inches` beside the unit picker `m`, so what the model holds is
invisible; `Escape` does not restore it. Wanted: the error under the
field, in plain words naming the accepted units (`in`), and Escape
reverting to the held value. Related: a-failure-reads-in-kernel-vocabulary.
