---
id: a-holes-seams-are-asked-at-every-cut-how-they-meet
kind: issue
title: a hole's two seams are asked at every cut how their faces meet, and hold no answer
status: open
opened: 2026-12-26
priority: P2
cost: S
refs: [an-edge-asks-three-times-how-its-faces-meet-and-holds-no-answer, every-cut-describes-every-recorded-skips-edges-again]
---


A hole's wall is two half cylinders, whose two seams the merge leaves as a
recorded skip. Every cut describes them again (`describe_edges`,
`crates/topo/src/boolean/ops.rs`), and the must-carry rule
(`must_carry_over_edge`, `crates/geom-brep/src/dihedral.rs`) then reads how
the two halves meet along each. A seam's description is its chart image, so
its own certification never reads that contact, and its certificate holds
none.

Counted with the contacts held
(`crates/sweep/tests/an_edge_holds_how_its_faces_meet.rs`): two readings for
each hole at every cut, the first after an extrusion and the later ones
alike, and nothing else of the plate is read afresh by the description or by
check 2. At 99 holes check 2 and the description together spend 14M of a
cut's 979M in the contact reader, and the seams are most of that.

## What to do

The rule is offered the contact that the edge's certificate holds, as the
certification is, and what it reads goes into the certificate that the edge
keeps. The extrusion cannot leave it: nothing it runs asks how a seam's two
halves meet. The first cut would read it, and the later ones hold it.

If the row on recorded skips' edges is taken first, a seam that stands is not
described at all, and this one closes with it.
