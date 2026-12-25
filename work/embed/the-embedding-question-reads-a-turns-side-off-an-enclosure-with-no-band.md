---
id: the-embedding-question-reads-a-turns-side-off-an-enclosure-with-no-band
kind: issue
title: The embedding question's held_to_turns reads a side off an enclosure's sign with no band held against it
status: open
opened: 2026-12-25
priority: P2
cost: M
---


**What happens.** `injective::held_to_turns`
(`crates/topo/src/injective.rs`) compares the side that a carrier arm proves
with the turn of a crease that tier 3 classed. The side comes from
`departing`, and is an enclosure's sign: no band is held against it. The
crease's turn is held to one, since a crease may lean the other way by as much
as ε along a part of its edge (C7, `crates/geom-brep/README.md`). A cell that
lies whole inside such a lean reads the side of the lean, and the arm refuses
`TurnContradicted` on a body whose classes are right.

**What it is not.** It refuses, and never accepts wrongly. No whole body that
reaches it has been built.

**What closes it.** The side is decided past the band before it is held
against a turn, and one within it holds nothing.
