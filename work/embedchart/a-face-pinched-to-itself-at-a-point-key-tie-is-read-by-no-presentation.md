---
id: a-face-pinched-to-itself-at-a-point-key-tie-is-read-by-no-presentation
kind: issue
title: A plane face whose ring passes through a point-key tie more than once is read by no presentation there, so its pair refuses departure at the gate
status: open
opened: 2026-12-06
priority: P2
cost: M
---


## Finding

Filed by lane `embedgate/point-key-ties` (2026-12-06), on
`embedgate/gate` with that branch's change: the injectivity question
names each vertex of a face's lifted boundary by its point-key class
(`clearance::PointTies`, `clearance::boundary_of`), so two vertices an
op put on one point key are one shared vertex (`injective::Shared`).

`topo::all holes_meeting_at_a_vertex::the_plate_less_the_wedges_union_records_its_splits_per_cone`
(member order `[2, 1, 0]`): the plate `PLATE` less the union of three
wedges meeting at `MEET = (1.5, 1, 1)`. The plate's top face (`1v1`,
the plane `z = 1`) has a ring that passes through `MEET` three times,
as three vertices on one point key (`9v1`, `48v1`, `49v1`): the face is
pinched to itself there, in three material sectors between the wedges.
Before the change the gate read that place as a crossing
(`BoundaryMeetsItself` at distance 0). With it the pair of the top
face and a wedge wall (`18v1`) sharing the ring's edge `14v3`, which
ends at the tie, refuses `Uncertified { arm: Departure }` at the depth
floor: a face whose boundary holds the shared vertex in more than one
corner is presented by no arm (`present_plane` reads one edge or one
two-line corner at a vertex), at any depth.

The ratified rule refuses such a tie typed until the question reads it
(`[topology.tiers]`: "a tie ... of a kind the question has no reading
for yet, refuses typed at the gate, naming it"), so this is a reading
to add, not a defect of the gate. Whether a face pinched to itself is
presented per corner, or read through its carrier against the partner,
is this row's question.
