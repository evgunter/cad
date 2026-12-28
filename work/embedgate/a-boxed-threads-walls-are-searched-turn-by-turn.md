---
id: a-boxed-threads-walls-are-searched-turn-by-turn
kind: issue
title: A thread held in ranges has its walls searched turn by turn: equal enclosures do not show that two nets hold one strut
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## Finding

`topo::screw_faces` answers two walls of a screw that share a strut by their
stored nets: both hold the strut as one column, equal pole for pole
(`Wall::holds_column`). On a body held in ranges (`Interval`) two equal
enclosures do not say that the numbers in them are equal, so it answers nothing
of such a body (`ScrewNet::is_stated_in_points`), and its walls are searched turn
by turn, as they were.

What is known of such a strut is tier 3's certificate: it lies within ε of both
walls. To part the walls on that would concede the ε, which this reading does
not. The other shared edges of a boxed body are read with that concession.

## Next

Either say that the two columns are one by construction, as the sweep that lays
them does, in something that a finished body carries; or read the strut as any
shared edge is read, and say in the module's docs what it concedes.
