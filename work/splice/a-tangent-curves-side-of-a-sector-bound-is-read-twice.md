---
id: a-tangent-curves-side-of-a-sector-bound-is-read-twice
kind: issue
title: A tangent curve's side of a sector bound is read twice: wall_side decides it and runs_into's parting re-reads it, and the second wins silently
status: closed
opened: 2026-12-07
priority: P3
cost: M
closed: 2026-12-24
---

Found by PR 8579's delta review (SPLICE, the germ-plane unit), filed as
outside that PR's fence.

## What

A fate edge leaving a vertex tangent to one of a sector's bounds has
its side of that bound read twice, by two readings of one second-order
fact (`[one-way.readings]`, `docs/DESIGN.md:347`):

- `sectors::runs_into` (`crates/topo/src/boolean/sectors.rs:2463`) first
  asks `within_curve` (`sectors.rs:1515`). For a bound with a curve
  behind it, that reads the edge's side through `curve_side`
  (`sectors.rs:1553`): its departure from the bound's wall
  (`wall_side`, `sectors.rs:1591`), which can decide the side of a
  tangent edge past the vertex.
- Where the edge's direction is parallel to the bound
  (`parallel_same_as`, `sectors.rs:2476`), `runs_into` then reads the
  same side again, one order down, from the two bends
  (`geom_brep::parting`, `sectors.rs:2487`), and returns that answer.

So where the wall reading decided the tangent edge's side, the parting
re-reads it and wins without either being checked against the other.
Where the two disagree, the answer is the parting's, silently.

## Reviewer's note

The delta review traced every Zero `wall_side` / `charged_side` give a
tangent curve to a correct within, or a typed refusal, so no row is
known wrong. The finding is the two readings: one of them should own the
tangent case, and the other should defer to it, or refuse where they
disagree.

## Done when

One reading answers a tangent fate edge's side of a sector bound, and a
row pins a pose where the two readings would disagree.

## 2026-12-07: the general form (SPLICE, `splice/sense-free-coplanar-overlap`)

`boolean::sectors::bounds_overlap` now reads a coplanar pair's curved bounds through the same wall reading (`within_curve_signs`), so the second-order side of a tangent bound is read in three places: `wall_side` / `charged_side`, `runs_into`'s parting loop, and `crescent`'s ladder (left for bounds with no wall). The later general form folds the second-order descent into one side reader that answers past a first-order tie on any bound, wall or none; that retires `crescent`'s ladder and `runs_into`'s parting loop together. Not built in that PR.


## 2026-12-23: LEVER builds this

LEVER's corners unit (`lever/corner-side`, on PR 9905's approved reading)
folds `curve_side`, `charged_side`, `crescent`'s ladder and `runs_into`'s
parting loop into one side reading, in its second PR, and pins the
disagreeing pose. It also found that `wall_side` steps over a stretch where
the tilt's side peaks in band, and returns the far side, for an ellipse or
spline against a line or circle bound. The first PR fixes that.

## Closed (2026-12-24)

One reading answers an edge's side of a sector's bound
(`geom_brep::claim::edge_side`, through `claim::corner`): `curve_side`,
`charged_side`, `crescent`'s ladder and `runs_into`'s parting loop are gone.
The pose where the two readings disagreed is the row
`an_edge_runs_into_the_face_it_stands_in_and_not_the_one_its_bend_starts_toward`
(`boolean/sectors.rs`).
