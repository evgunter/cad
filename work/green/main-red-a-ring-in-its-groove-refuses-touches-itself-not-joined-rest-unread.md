---
id: main-red-a-ring-in-its-groove-refuses-touches-itself-not-joined-rest-unread
kind: issue
title: main red: a union that joins a ring to its groove refuses TouchesItself where its row pins JoinedRestUnread
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-27
---

Seen by LATHE on main `2679730657` at the default ε, in the slow set:
`sweep::all an_op_never_joins_two_pieces_that_rest_on_each_other::a_union_that_joins_two_pieces_on_a_curved_seat_refuses`
fails at its fifth scene, "a ring in its groove":

```
left: TouchesItself
right: JoinedRestUnread
```

The union is refused either way. Which refusal is right there is not weighed,
nor since when it differs. `TouchesItself` is the kind that the row pins for a
pin of its bore's radius.

## Closed (2026-12-27): settled by IMPORTGATE's PR 11828; the move was SCALAR's PR 11813

Passes on main `8d9204a1f14` at every ε (GREEN, lane A, round 12, locally).
**IMPORTGATE's PR 11828** (`5895c438712`, "a ring joined to its groove
refuses with the area proved") moved the row's fifth scene to
`TouchesItself`, the definite refusal: the area of the seat is proved, so the
union refuses for that reason and not for want of a reading. It merged after
the 12-27 nightly, which is why that run read the row red.

The reading moved with **SCALAR's PR 11813** (`73d9257c580`, "topo's own code
reads a face's surface through its view"), bisected on main's first parents
inside the range PR 11828 gave (green on `9f31b433a3d`, red on
`8ecefde7ed2`): green on `defc1d09c3f`, #11247, the merge before, and
`8ecefde7ed2` is that merge with the tracker's render. The op refuses before
and after, so no body joins wrongly. Not from nearpoint.
