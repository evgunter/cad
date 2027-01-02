---
id: the-expression-vocabulary-has-no-square-root-and-its-refusal-names-none
kind: issue
title: a field refuses sqrt(3) as 'not a function this expression vocabulary has', and names none of the functions it does have
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by the daily UX drive of 2026-12-24 (a hex standoff: 10 mm across flats, 30 mm long, a 3.2 mm bore, a 0.5 mm chamfer on the top edges), driven at 1400 × 900 on main `a7ec4731b` with `crates/viewer/examples/drive.rs`. Every script starts `window 1400 900`, `click "Add"`, `click "New profile"`, `click "m"`, `click "mm"`.

## Finding

`click "Add path loop"`, `click "pick a verb"`, `click "start at"`,
`click "0 mm" 0`, `type "10 mm / sqrt(3)"`, `key Enter`: the field
keeps the text and says under it

> the expression did not parse: parse: byte 8: "sqrt" is not a function
> this expression vocabulary has — Escape puts back the value held

- **The vocabulary has no square root.** It is `sin`, `cos`, `tan`,
  `atan2`, `min`, `max` and `scalar`
  (`crates/editor-core/src/parse.rs:1190`). A square root is the first
  function a hexagon, a diagonal or a bolt-circle chord asks for; the
  workaround here was `5 mm / cos(30 deg)`. (`sqrt` of a length is an
  area's root, so a dimension rule comes with it.)
- **The refusal names none of the functions there are**
  (`ParseError::UnknownFunction`, `parse.rs:262`), so the only way to
  find `cos` is to guess it.
- It is said in parser words: "parse: byte 8", "this expression
  vocabulary". The closed row `bad-input-is-reported-far-from-the-field`
  moved the reason under the field; its words are still the parser's.

The function table is `editor-core`'s ground; filed here because it was
found from the viewer.

Filed by the daily UX drive.
