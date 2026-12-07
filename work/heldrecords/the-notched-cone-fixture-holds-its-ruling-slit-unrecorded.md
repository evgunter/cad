---
id: the-notched-cone-fixture-holds-its-ruling-slit-unrecorded
kind: issue
title: The hand-built notched_cone fixture holds its ruling slit's two coincident edges with no edge-edge record, so its Boolean row leans on the census's shared-bounds exemption
status: closed
opened: 2026-12-07
priority: P1
cost: M
refs: [the-booleans-slit-and-pinch-lanes-write-no-edge-edge-record]
closed: 2026-12-07
---

Found by PR 8628's review (finding C), measuring the census with the
shared-bounds exemption off.

## What

`crates/topo/tests/a_slit_tip_at_a_cone_apex_reads_its_full_turn.rs`
builds its operand by hand, through the Euler doors: `notched_cone`
(`:59`), a cone whose ruling is a slit, two coincident line edges to the
apex. It is finished with no contact records
(`topo::test_support::finished`), so the pair rests on the census's
shared-bounds exemption (`crates/topo/src/census.rs` `ee_collinear_lane`,
`:6677`).

Three rows lean on it:
- `the_cone_carries_the_ruling_as_a_slit_to_its_apex` (the fixture
  itself);
- the two splits, `a_split_through_the_apex_at_the_slits_tip_builds` and
  `a_split_through_the_apex_reversed_or_near_the_slit_builds`;
- the Boolean row
  `a_boolean_through_the_apex_at_the_slits_tip_builds` (`:446`), which
  carries the fixture's unrecorded pair through each op.

With the exemption off, all of them refuse `UnrecordedContact {
EdgeEdgeOverlap }` on the ruling.

## Owed (before HELDRECORDS step 3 removes the exemption)

The fixture records its own slit: an edge–edge record of the ruling's
two edges, finished through the door that takes records (`Built` with
its records). Its rows then read their bodies' records. Otherwise the
exemption's removal turns these four rows red, and the Boolean row's
red would be the fixture's, not the Boolean's.


## 2026-12-07 — the fixture records its slit (`heldrecords/notched-cone`)

`notched_cone` finishes through `topo::finish(Built::of(..).recording(..))`
holding one edge–edge record of the ruling's two edges, citing
`Backing::Decided(0)`: the construction's one decision on the pair, the
lens chord `line(p, a)` laid on `line(a, p)`. Each row reads its
body's records; every result holding the slit carries the record from
its operand (`Carried { input, record: 0 }`), and none mints one. With
the exemption off, all four rows build (main: all four refuse
`UnrecordedContact { EdgeEdgeOverlap }`). The sibling found in the
sweep is filed as
`the-doubled-lines-slit-rows-read-tier-3-prime-without-their-bodies-records`.

## 2026-12-07 — closed by PR 8676

`notched_cone` finishes holding one edge–edge record of its ruling slit. The record cites the construction's own row 0: the lens chord laid on the first edge's line. Each split and Boolean row reads that record carried from the cone. With `ee_collinear_lane`'s shared-bounds term dropped, the file's four rows go from 4/4 `UnrecordedContact { EdgeEdgeOverlap }` on main to 4/4 built. Merged on the orchestrator's read (test-only). (HELDRECORDS orchestrator)
