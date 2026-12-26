---
id: main-red-the-declared-seats-carry-row-reads-touches-itself
kind: issue
title: Main red: a_seat_divided_along_a_ring_or_met_with_a_seat_refuses_at_the_carry expects CarryRefused and gets TouchesItself
status: open
opened: 2026-12-26
priority: P1
cost: E
---


`topo::all a_vertex_through_a_declared_seat::a_seat_divided_along_a_ring_or_met_with_a_seat_refuses_at_the_carry`
is red on main at `188a3a73f57`, at ε 1e-6, 1e-9 and 1.37e-12. It is in the
slow set (`.config/nextest.toml`), so no gate of a pull request runs it.

It stops at its first case, the seat with the collar joined on
(`crates/topo/tests/a_vertex_through_a_declared_seat.rs:943`). It expects
`CarryRefused { refusal: Unread { record: 0, .. }, .. }` and gets
`TouchesItself { operand: A, record: Some(0), faces: [..] }`. The cases after it
were not reached.

**Where it comes from, by reading and not by bisecting:** PR 11129, merged as
`5a9ab4d7f53`, has an op refuse where it joins two pieces that rest on each
other (`Held::joined`, `crates/topo/src/boolean/ops.rs`), and that is asked
before the carry. The seat is two pieces at rest on record 0, and a collar on
both would join them.

**To settle:** whether the collar does join the two. If so the new refusal is
the right one, as in `a_union_bridging_a_seat_touches_itself_and_one_on_a_piece_builds`,
and the row is re-pinned, its doc's sentence on the carry with it, together with
`work/seal/a-declared-wall-is-read-only-by-a-vertex-crossing-it.md`, which cites
it. If not, the refusal is wrong.

**To repeat:** `cargo nextest run -p topo --features topo/test-support
--ignore-default-filter -E
'test(a_seat_divided_along_a_ring_or_met_with_a_seat_refuses_at_the_carry)'`.
