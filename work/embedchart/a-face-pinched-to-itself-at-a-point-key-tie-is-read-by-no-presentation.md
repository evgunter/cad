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

## Re-measured 2026-12-17 on `bf4bee2c0d` (`embedchart/p2-triage`)

CHANGED: the witness does not reproduce on main, because the row's
premise is not on main. The point-key tie reading (`clearance::PointTies`)
exists only on `embedgate/gate`. That branch is not an ancestor of main,
and main's `clearance.rs` has no `PointTies`. Through the census door of `embedchart/run-junction-measure-final` `a9195069a8` (clearance.rs and validate.rs only), dev opt-level 1, on `embedchart/p2-triage-measure`,
`topo::all holes_meeting_at_a_vertex::the_plate_less_the_wedges_union_records_its_splits_per_cone`
reads 33 `Embedded` and 6 `Crosses(Coincidence)`. The coincidences are at
1.7e-15 to 1.9e-15, between faces such as `7v5` × `13v5`, `14v3` × `17v1`
and `11v7` × `18v1`, so there is no `Departure` refusal on `1v1` × `18v1`.
The row was not re-measured on `embedgate/gate`.

## Read 2026-12-26 (nothing run)

- "Presented by no arm" no longer holds for a vertex passed more than once:
  `crates/topo/src/injective.rs` now has `read_by_visits`, `visited_alone`
  and `read_visits`, which read one corner per visit of the loops
  (`Presentation::Sectors`) on a plane or a cylinder.
- They do not reach this row's pair. `read_by_visits` answers `None` unless
  the pair shares the vertex and no edge there, and the top face and the
  wedge wall share the ring's edge `14v3`, which ends at the tie.
- A plane's visits of two lines are read at any angle (`visit_reads`), so the
  three sectors at `MEET` are of a kind it reads, were the edge not shared.
- `PointTies` is still in no file under `crates/`, so on this checkout the
  three stored vertices are not one shared vertex by that route.
- What is left is therefore narrower than the title: a multiply passed
  vertex with one of its edges shared.
