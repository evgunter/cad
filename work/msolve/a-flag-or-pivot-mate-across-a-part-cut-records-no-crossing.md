---
id: a-flag-or-pivot-mate-across-a-part-cut-records-no-crossing
kind: issue
title: A flag or a pivot mate that crosses a part cut leaves no interface crossing, so the part's face can go unnoticed
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by `msolve/flag-pivot-structural`, by reading; not run.

`split` (`crates/editor-core/src/refactor.rs`) records a constraint
whose two sides fall on opposite sides of the cut as an `InterfaceCrossing`,
so that evaluation refuses `CrossingUnverified` once the part-side name no
longer resolves (`crates/editor-core/ASSEMBLY.md`, *Crossings*). It asks
`mate::rested_faces` for the two faces, which answers for a mate of two faces
read as planes and `None` for every other. A flag mate rests two faces as
well, and names an edge or a second face on each side; a pivot mate names a
rim. Neither is recorded, and nor was an axis mate before them.

So a bracket seated flush by a flag mate, its plate then split off into a
part of its own, leaves no record that the bracket stands on the plate's top
and front edge.

**To do.** Decide what of a flag and a pivot crosses (each cell they read, or
the seat's two faces alone), and read an axis mate by the same rule.
