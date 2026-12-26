---
id: a-parts-uses-are-not-counted-where-nothing-followed-says-whose-its-shape-is
kind: issue
title: A lost copy of a part is reported and does not refuse where only an unlinked placement could say whose its shape is
status: open
priority: P1
opened: 2026-12-26
---

Found in the second review of PR 11529 (its MINOR 1), which closed the
spellings that a record or a link states.

`entities/said/uses.rs`, `Ties::of`, learns which part a representation is
of from the shape's own records (`kinds::stated_by`, `kinds::shape_of`) and,
where none says, from a placement that is linked to a use of the part. Where
neither says it, a file that uses the part twice and places it once imports
with one copy. Each use is reported (`NoShapeRead`), and the report says that
copies may be missing, but the file does not refuse as it does otherwise
(`UsesUnplaced`).

What is left, all written by hand and in no committed file:

- **another definition ("view") of the part**: the uses name one
  `PRODUCT_DEFINITION`, the shape is stated of another with the same
  formation, and no placement is linked to a use;
- **any record of the shape that is not followed**, with no link.

Two definitions of one formation cannot simply be read as one part: a file
may state its assembly twice, once for each view, and place the parts in one
of them alone. Counted together, the other view's uses would then lack a
place, and a file that is read right today would refuse.

**The other way about**, a file read right may refuse: a sub-assembly used
twice and placed twice, whose representation neither a record nor a link says
is its own. Its uses are then counted as its parts'
(`uses::holders`), and the part is placed in it once.

## Fix

Say of a representation that no product is shown to have, and that the
assembly places, whose it can be: by the parts' formations, and by the
placements into it. Refuse where one reading alone fits the counts.
