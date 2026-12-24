---
id: a-name-typed-into-a-field-reads-as-a-parse-failure-far-from-its-offer
kind: issue
title: a variable name typed into a number field reads in red as 'parse: byte 0: … is not a parameter this document declares', while the offer to make it is at the foot of the Variables pane, 400 points away
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by the daily UX drive of 2026-12-24 (a hex standoff: 10 mm across flats, 30 mm long, a 3.2 mm bore, a 0.5 mm chamfer on the top edges), driven at 1400 × 900 on main `a7ec4731b` with `crates/viewer/examples/drive.rs`. Every script starts `window 1400 900`, `click "Add"`, `click "New profile"`, `click "m"`, `click "mm"`.

## Finding

With the standoff's Extrude selected, `click "20 mm"`, `key A ctrl`,
`type "length"`, `key Enter` (to drive its distance by a variable, as the
README describes: "A formula that names an undeclared variable is
refused, and offers to make it"):

- Under the field, in red: 'the expression did not parse: parse: byte 0:
  "length" is not a parameter this document declares — Escape puts back
  the value held' (`crates/editor-core/src/parse.rs:278`).
- The offer, "create variable length?" with a name field, **Create
  variable** and **Cancel**, is at the foot of the window in the Variables
  pane (y 836–878 of 900, `crates/viewer/src/session/refuse.rs:1582`),
  about 400 points below the field, and the red line does not point to
  it.

What a person asked for reads as a failure, in parser words, and the way
on is out of the eye's path; in a shorter window it is the last rows of a
pane 82 points high. The field's own line could say that `length` is not
a variable yet and carry the offer itself.

Filed by the daily UX drive.
