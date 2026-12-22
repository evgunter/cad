---
id: three-solids-on-one-line-leaves-two-vertices-a-hair-apart-unrecorded
kind: issue
title: three_solids_on_one_line's Boolean leaves two cells about 2e-16 apart with neither a shared key nor a record, and the at-rest gate refuses BoundaryMeetsItself
status: closed
opened: 2026-12-06
closed: 2026-12-07
priority: P0
cost: M
refs: [the-booleans-slit-and-pinch-lanes-write-no-edge-edge-record]
---

Found by `heldrecords/slit-pinch-records` (PR 8628), measuring the
row's named tests on `embedgate/gate` with that PR's diff applied, and
by its review.

## What

On `embedgate/gate`, every one of
`crates/topo/tests/three_solids_on_one_line.rs`'s eleven Boolean rows
that the at-rest gate refuses refuses `BoundaryMeetsItself` with the
two witness points about 2e-16 apart, not on one point:

- `(1.5, 1.0, 1.7)` and `(1.5, 1.0, 1.7000000000000002)` (faces
  `1v1`, `10v1`);
- `(1.5, 1.0, 1.81)` and `(1.4999999999999998, 0.9999999999999999,
  1.8099999999999998)` (faces `1v1`, `15v1`; for example
  `three_prisms_touching_along_one_line_build_one_body_in_every_member_order`,
  "three prisms and the plate, member order [3, 2, 1, 0]: step 3").

The two cells there hold neither one point key nor a contact record.
So the gate's point-key ties
(`work/embedgate/the-embedding-question-reads-two-vertices-on-one-point-key-as-one.md`)
do not clear them, and PR 8628's parting record does not either: those
rows pass tier 3′ on main with the census's shared-bounds exemption off.
The heights are the 1.7-high prism's top and the moved bridge's top
corner (1.81) on the contact line `x = 1.5, y = 1`.

## Measured, not yet traced

- A probe over every member order and every prefix of
  `three_prisms_touching…`'s fold, on main at PR 8628's head, found no
  two vertices on distinct point keys within 1e-12. So the cells the
  gate reads are probably not two vertices of the Boolean's own result:
  a vertex against an edge's or a face's interior, or a station of the
  faces' own reading.
- The test's `fold` (`three_solids_on_one_line.rs`, `fn fold`)
  re-finishes each step's body with no records
  (`topo::finish(topo::Built::of(r.body.clone().into_body()), …)`), and
  `every_order`'s `dropped` counts already pin edge–edge rows the fold
  loses. A record the Boolean wrote and the fold dropped would read
  exactly like this.
- The site that mints the pair is not found; it did not read quickly.

## Owed

Find which two cells meet there, and whether the Boolean decided them
one (then a shared key or a record is owed, at the door that decided
it) or the fold dropped the record (then the test hands the next step
its operand's records). Not fixed in PR 8628.


## Closed (2026-12-07, PR 8660)

Settled by PR 8660. The test's `fold` dropped each step's records:
it re-finished the body with none, so the next union met the cells
unrecorded. PR 8660 fixed the fold, so it is not the Boolean's site.
