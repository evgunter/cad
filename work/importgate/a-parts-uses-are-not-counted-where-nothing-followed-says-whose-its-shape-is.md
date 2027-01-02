---
id: a-parts-uses-are-not-counted-where-nothing-followed-says-whose-its-shape-is
kind: issue
title: A lost copy of a part is reported and does not refuse where only an unlinked placement could say whose its shape is
status: open
priority: P3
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

## Whether a file does either: none found (2026-12-26)

Both halves are for files that nobody is known to write, so the row is P3
and nothing was built.

- **The 152 STEP files in the tree** were searched for both. Eight have an
  assembly, with 47 uses and 47 placements. Every placement is linked to a
  use, a record of its own shows a shape of every part used, no two product
  definitions share a formation, and every representation that is placed, or
  placed into, is shown as a product's or tied to one that is. A file
  written with both faults is caught by the same search.
- **Exporters.** The committed assemblies hold no other spelling. STEP
  Tools' guide to assemblies, read as a search summary only, asks for the
  link in every file, since nothing else tells two uses of one part apart. A
  search found no exporter that omits it, and none that states a part's
  shape of another definition than the one it uses. That is no proof that
  none does.

A file from a real tool that reports `NoShapeRead` beside a shape that it
has, or that refuses `UsesUnplaced` and is sound, raises this.

## Fix

Say of a representation that no product is shown to have, and that the
assembly places, whose it can be: by the parts' formations, and by the
placements into it. Refuse where one reading alone fits the counts.
