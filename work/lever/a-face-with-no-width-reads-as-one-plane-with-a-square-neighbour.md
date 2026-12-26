---
id: a-face-with-no-width-reads-as-one-plane-with-a-square-neighbour
kind: issue
title: a face with no width reads as one plane with a square neighbour, and the merge refuses on their orientation
status: closed
opened: 2026-12-25
priority: P2
cost: E
refs: [10863, 7948]
closed: 2026-12-26
---


## The finding

The face-pair door (`crates/topo/src/boolean/carrier_pair/verdict.rs`,
`read`) takes two faces as one carrier where every point of each is on the
other's carrier (`CarrierPairRead::EveryPoint`), and then reads which way
the two face. A face with no width meets the first question and answers
nothing by it: all its points lie on one line, which many planes hold. Where
the other face is square to it, the orientation is a cosine of exactly 0,
and the pair refuses (`PlaneEqRead::Orient`, `Neighbours(Orientation)`).

## The body

A bolt standing on a plate, the seat between them declared, united with a
post of two blocks that touch at `x = 0`, the post's own seat recorded
(`crates/topo/tests/a_vertex_through_a_declared_seat.rs`,
`a_seat_divided_along_a_ring_or_met_with_a_seat_refuses_at_the_carry`). The
output stage's coplanar merge (`merge_coplanar_faces_staged`,
`pair_continues`) asks the door about a face on the seat's plane `z = 0.2`
and one on the post's inner wall `x = 0`. Each has one loop of two vertices,
`(0, 0.1, 0.2)` and `(0, -0.1, 0.2)`, with two edges between them: the strips
left where the post's two touching walls cross the seat's plane.

On main the merge passes the pair on, and the union refuses at the carry
(`CarryRefused`). On `oneround/ev-definite-sign` it refuses in the merge, and
that row is red for it.

## How far it reaches

900 operations at ε = 1e-9, on `35ae273702b` and on main's `06416d11d66`: six
bodies (a plate, a wall, the bolt on its plate with and without its record,
two pairs of touching plates) against five posts, `∪`, `∖` and `∩`, both
orders, five poses. Both trees build the same 355 bodies at the same volumes.
They differ in 60, every one a union that main refuses at the carry, and
reading this pair as two carriers gives main's answer in all 60. So no body
that main builds met it. It is a grid and no proof, and a carry that comes to
build these unions would meet this refusal first.

## What it waits for, and what it has to hold

It waits for question 1 of PR 10863. On a yes, two neighbours not shown to be
one surface stay two and nothing refuses, so the merge passes this pair on
and the carry answers as on main. The build after that answer holds:

- a face with no width shows no plane, so a pair whose orientation reads Zero
  is two carriers;
- the row's own words, `CarryRefused`, are back.

## Closed

A pair whose orientation reads Zero is two carriers, so the merge passes it
on, and the union refuses at the carry in the row's own words:
`a_seat_divided_along_a_ring_or_met_with_a_seat_refuses_at_the_carry`. The
face with no width still holds a run of its neighbours apart where it stands
oblique to them: `a-face-with-no-width-oblique-to-its-neighbours-holds-their-run-apart`.
