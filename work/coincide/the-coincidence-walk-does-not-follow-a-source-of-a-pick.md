---
id: the-coincidence-walk-does-not-follow-a-source-of-a-pick
kind: issue
title: The coincidence walk does not follow a source that reads a pick, so its rows have no construction
status: open
opened: 2026-12-24
priority: P2
cost: S
---

`coincide::construction` (`crates/editor-core/src/coincide.rs`, `walk`) asks
`doc.pick(read)` of the read it stands at. A source that reads a pick is no
pick, and `Doc::operation_of` takes it to the copy, whose names are not the
piece's. So the walk refuses `Unwalked::Through` there, for each cell that a
node reads through the source. The answer is on the safe side: nothing is
proven that should not be.

The document: `inner`, a bolt and a plate assembled; `outer`, two placements
of `inner` side by side; a copy of `outer`; and a union of the two bolts
picked out of that copy. Its members are written once as the picks and once as
`Operand::Source` over the same picks. The fixture is `nested` in
`crates/editor-core/tests/a_pick_is_placed_by_every_copy_it_stands_in.rs`, at
`beyond = 1.0`. A name declared over a named pick is the same source.

Measured over the union's rows:

- The two bolts: written as picks, each of the 7 unproven rows names both
  constructions, with the placements that they pass. Through the sources all 7
  say `Through` on both sides, so the finding cannot say what the two were made
  by. The 2 proven rows are proven either way.
- One bolt with its own draft: 5 rows are proven `SameConstruction` as a pick,
  and `MarginIdentity`, by the replay, through the source.
- One bolt with its own split: 9 rows go the same way.

No row was found that is proven as a pick and unproven through a source. One
would be a row whose cells are one construction and whose margin the replay
does not find identically zero.

A placement's source is followed (the walk reads it by `through_sources`), so
a copy of a source of a pick is not affected. What is: a boolean, a split, a
draft or another operation that reads the source itself. How common that is in
written documents was not counted.

What might mend it, not tried: `walk` takes a plain read through its sources
before it asks for a pick. A read of one member of a family has to stop where
`through_sources` stops.
