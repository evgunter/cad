---
id: a-chamfers-edge-that-turns-from-ridge-to-valley-stands-in-silence
kind: issue
title: A chamfer whose edge turns from a ridge to a valley has to be cut at the turn or refused
status: open
priority: P1
cost: M
opened: 2026-12-29
refs: [a-chamfer-along-two-crossing-cylinders-refuses, a-body-stands-whose-edge-check-4-ran-out-of-work-on]
---

A chamfer leaves its support at an angle that changes along the edge, and the
angle can go through zero. There the edge turns from a ridge to a valley. Such
an edge has no one class, and C7 (`crates/geom-brep/README.md`) says so: it is
undecided.

**A finished body that holds one passes every check, and nothing is said.** The
places read on the edge can all lie on one side of the turn. What is not proved
is then the stretch between them (`WedgeRung::Span`), and check 4 leaves such an
edge unmarked and raises nothing (`crates/topo/src/validate.rs`,
`wedge_reading`). Before PR 12083 the edge was read as one ridge, so it passed
then too.

The witness is a ring out of a wall:
`a_chamfers_edge_that_turns_both_ways_is_no_one_crease`
(`crates/geom-brep/src/described_contact/rows.rs`), which holds that the answer
is `WedgeRung::Span`.

No chamfer of this kind can be asked for yet: the carve cuts none beside a
fitted band. When it does, it knows the two feet, and so where the chord lies in
the support's tangent plane.

## Done when

A chamfer whose edge turns is either cut into edges that each turn one way, with
a vertex between them, or refused by that reason. A row holds the ring out of a
wall to it, on a body.

The silence of check 4 on any edge that is not proved is
`work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md`.
