---
id: main-red-a-ring-in-its-groove-refuses-touches-itself-not-joined-rest-unread
kind: issue
title: main red: a union that joins a ring to its groove refuses TouchesItself where its row pins JoinedRestUnread
status: open
opened: 2026-12-27
priority: P1
cost: M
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
