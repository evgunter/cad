---
id: main-red-a-flush-union-at-the-session-boxs-wall-escalates-its-endpoint-end-check-at-1e-12
kind: issue
title: Main red at 1c22b9c7ec, ε 1e-12: the flush union at the session box's wall escalates carrier_endpoint_end on f64
status: open
opened: 2026-12-05
priority: P2
cost: E
---


Found by PR 7262 (`oneround/turn-lever`): its hosted `test (kernel)`
(run 47453372008, on GitHub's merge `9eb2deac2c` of the branch into main
`1c22b9c7ec`) was red on this row in the ε 1e-6/1e-12 step, and it is
red the same way on a clean build of main's tip.

## Measured

On main `1c22b9c7ec`, `CAD_TOLERANCE_EPS=1e-12 cargo nextest run
--profile ci --ignore-default-filter -p sweep -E
'test(/a_flush_union_at_the_session_boxs_wall_holds/)'`
(`CARGO_INCREMENTAL=0`): the row panics at
`crates/sweep/tests/self_intersection_proves_injectivity.rs:4872`:

    the op builds: Err(CrossingInsertion { operand: A, edge: EdgeKey(11v1),
    source: DescriptionUncertified { edge: Keyed(EdgeKey(11v1)), error:
    Escalated { check: EndpointEnd, sample: 8, cause: Indeterminate { margin:
    MarginDiag(Enclosure { lo: 0.0, hi: 1.3642420526593924e-12, .. }),
    terminal_sliver: false, band: Band { zero: 1e-12, escalate: 1e-11 },
    predicate: Some("carrier_endpoint_end") } } } })

The branch's head reads the same error at the same line.

`work/censusread/a-flush-union-at-the-session-boxs-wall-does-not-build-at-interval-at-the-tightest-eps`
holds the same fixture at 1e-12 on `Interval`, escalating
`bool_contact_edge` on an enclosure 1.5e-12 wide; this reading is the
`f64` row's and another predicate, so that row does not name it. No
cause is measured here.

## Done when

The row is green at 1e-12 on main, or states at 1e-12 the refusal it
reads, with the reason; or the censusread row takes this reading in and
this one closes onto it.

