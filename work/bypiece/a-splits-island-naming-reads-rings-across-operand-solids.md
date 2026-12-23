---
id: a-splits-island-naming-reads-rings-across-operand-solids
kind: issue
title: A split's island naming nests rings over a side's pieces without reading which operand solid each lies in: unmeasured whether a cross-solid island row is wrong
status: open
opened: 2026-12-22
priority: P3
cost: E
---

Filed by `bypiece/split-of-overlapping-assemble` (PR 9739), 2026-12-22.

## What

`record_islands` (`crates/topo/src/splitting/finish.rs`) records which
ring of a side's finished plane pieces holds which other piece
(`SplitNaming::islands`), through `section_loops::nest` with no operand
solids (`None`). The topology's nestings (`nest_hole_sections`,
`nest_slit`) now hold a loop only in an outline of its own operand solid
(`section_loops::may_hold`). The naming's does not: over an assembly, a
piece of one operand solid standing in the ring of another's section (a
rod narrower than a tube's bore, inside it) would be recorded as that
ring's island.

It is naming only, over side bodies whose shells the distribution
re-mints, so the operand's shell map does not apply there; the split's
descent does (`OperandSolids::descent` maps each side shell to its
operand solid).

## Owed

Split a tube and a rod standing in its bore, apart from its wall, and
read the island row the names take. If a piece of another operand solid
is named as the ring's island, hand `record_islands` the descent.
