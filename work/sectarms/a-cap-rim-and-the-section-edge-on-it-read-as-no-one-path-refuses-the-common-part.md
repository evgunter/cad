---
id: a-cap-rim-and-the-section-edge-on-it-read-as-no-one-path-refuses-the-common-part
kind: issue
title: Two lofts on one sketch plane: whether a cap's rim and the section edge laid on it are one path does not read, and the common part refuses
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P0
cost: M
---


Behind stop 4 of
[the crossing lofts](two-crossing-lofts-refuse-every-boolean.md), seen in a
scratch build at 1e-9 that steps past it. Two lofts that stand on one sketch
plane share that plane between their caps. Refusing
`CarryRefused { DivisionUnread }`:

- the common part, of all three pairs tried: two lofted cylinders of one
  height, two of heights 2 and 1.5, and two barrels, each off the other's
  axis on the plane `z = 0`;
- the union of the two barrels.

## What is asked

`Interior::chords` (`crates/topo/src/boolean/ops.rs`) lists the cells that a
cut minted inside a divided face, for the record of the glued caps to be
carried onto its pieces. A section edge on the face's boundary has a copy
that bounds the neighbour, and is left out. `Interior::is_copy` tells a copy
from an edge that joins the same two points another way by reading the two
curves (`census::edges_are_one_path`). Here one is a cap's rim, or a part of
it, and the other the section edge laid on it, and the reading does not
settle.

What the section or the glue already decided about the two edges is not
traced yet: it needs stop 4's build. By reading alone, PR 10706 at
510bd4c097 (an edge of a glued face lies on its partner by the glue's
record) does not reach it: it changes neither `is_copy` nor
`edges_are_one_path`.

## Closed

Cured by PR 10867, which the scratch build above predates: the carry reads
the join's own note of the operand edge a minted chord runs along
(`join::Connected::along`, read by `Interior::is_copy`). With it merged into
that build all three intersections build, two cylinders of one height at
1.69997057 and of two heights at 1.27497792, both the closed form. With
`is_copy` told to ignore the note all three refuse again, with the same
records.

The union of the two barrels passes the carry and then answers
`ResultInvalid` (`RowInterval`, and `ResidualExceeded { check: MapResidual }`
on four half-edges). That one is carried by stop 4 of
[the crossing lofts](two-crossing-lofts-refuse-every-boolean.md), which it
stands behind.
