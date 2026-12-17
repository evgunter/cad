---
id: a-one-body-node-reading-two-members-of-one-family-reaches-an-unreachable
kind: issue
title: A one-body node reading two members of one family reaches an unreachable!: mirror(xs[k], plane(xs[i].f)) projects both into one map
status: closed
opened: 2026-11-24
priority: P1
cost: M
closed: 2026-12-01
---


Found by the member-read-key lane (PR 7512) re-running a review probe
after merging `main` at `f2815a23`. Executed: the panic below is the
probe's.

`xs` a family a binder `{k in …}` yields; `reader = mirror(xs[k],
plane(xs[(k + 1) mod 2].f))`, `f` a face of a member. Evaluating
`reader` panics:

```
crates/editor-core/src/eval/wire.rs, with_replaced:
internal error: entered unreachable code: a node read two bodies of
RecipeNodeId(…) into one map: project it read by read
```

`wire::run_op` projects a one-body node's reads all at once
(`reads_projected` over `body_rows`, its `per_operand` list names the
nodes projected read by read, and a mirror is not one), and
`body_rows` hands it the mirror's body and, for a pose read directly
off a cell, that cell: two member reads of `xs` at two members, into
one map keyed by the operation. `with_replaced` announces that as a
kernel bug, and a document reaches it. Before a yield was a family to
every reader, the body seat's read was plain (the member that stands,
no projection), so only the pose's read was projected.

DESIGN `[failure.taxonomy]`: reachable by input, so a typed refusal or
a build, not row 4.

The probe that found it now mirrors a member of a second family
(`member_read_shapes::a_mirror_across_another_members_face`).

**Owed:** the mirror (and any other one-body node whose pose reads
another member of its body's family) projected read by read, or
refused typed at the door; a row.

## Closed (2026-12-01)

Fixed on PR 7938 (`formwords/binders`). The unification alone did not
fix it: the probe still panicked on that branch, because `run_op` still
projected a mirror's body read and its plane's read into one map. A
mirror, a split, a datum and an instance each evaluate their pose off
the results as they stand, so each now projects its body seat alone
(`wire::run_op`'s `per_operand`), or nothing. Two members of one family
read at the body and at the pose are then never in one map.

Rows (`member_read_shapes`):
- `a_mirror_across_another_member_of_its_own_family`: `mirror(tall[k],
  plane(tall[next].f))` builds once per member over each of the six
  faces, and moves with `p`.
- `a_split_by_another_member_of_its_own_family`: `split(tall[k],
  plane(tall[next].f))` builds per member, or refuses typed. It reaches
  the `unreachable!` with `Node::Split` taken back out of `per_operand`.
