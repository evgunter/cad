---
id: main-red-the-union-of-a-seat-and-a-collar-refuses-touches-itself-where-the-row-pins-the-carry
kind: issue
title: Main red (slow set): the union of a seat and a collar refuses TouchesItself, where the row pins a refusal of the carry
status: open
opened: 2026-12-26
priority: P2
cost: C
---


`topo::all a_vertex_through_a_declared_seat::a_seat_divided_along_a_ring_or_met_with_a_seat_refuses_at_the_carry`
is red on main at `f8437799d7` (ε unset, so 1e-9; dev profile), and on
`bypiece/blend-rest-within-fill`, which has that main merged, with the same words.
It is in the slow set.

`crates/topo/tests/a_vertex_through_a_declared_seat.rs:943`: "seat ∪ collar, at
rest: refuses CarryRefused, got Err(TouchesItself { operand: A, record: Some(0),
faces: [FaceKey(2v1), FaceKey(7v1)] })". The row pins a `CarryRefused` whose
record is `Unread`. Both refuse, so nothing wrong is built.

**Suspect, not bisected:** `ae9b8bc6a2` ("The result gate asks the flat faces of
two pieces an op joins whether they rest on each other"). Other rows of the same
file expect `TouchesItself`. If the new refusal is the right one, the row and its
doc want the new words. It was not run on a later main.
