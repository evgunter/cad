---
id: a-duals-role-read-copies-its-operand-out-though-the-operands-finish-holds-the-base
kind: issue
title: A dual's role read copies its operand out per read, though the operand's finish already holds its base body
status: closed
opened: 2026-12-19
closed: 2026-12-24
priority: P2
cost: M
---


## The finding

The switch (`a-replay-finish-admits-a-body-the-builds-own-finish-refuses`)
was asked to remove the piece sort's copy per role read: "one copy per
finish, read by the base's own passes". It did not. Once a dual's
finished body is the pair (`topo::OverBase`), the operand a Boolean or
a split reads already holds its base body, finished, but the readers
that ask a shell's role at a dual are handed the dual body alone
(`&Body<Dual<_>>` through the pair's `Deref`) and copy it out again per
read: `topo/src/props.rs` `base_roles` (through
`AtRestPolicy::roles_at_base`), reached from `members_at_base` and
`role_at_base`, the latter from `solid_contain.rs`'s point containment.
The measurement of that cost is on the switch's row, "the piece sort's
copy per role read" (far brick ∪ needle: 6 copy-outs per Boolean, 5 of
them of the same operand; 17–18 ms against 11.4 ms with no copy).

## Asks

Hand the role readers the operand's base where one is held (the
pair's `base()`), so a read on a finished operand copies nothing; a
read on a body in construction (the Boolean's own working body) still
copies, once per walk. Whether the containment reader can take the pair
without a second door at every scalar is this unit's to weigh.

## A count at the switch's head (2026-12-19, not pinned)

Measured once at PR 9610's head with a scratch counter on
`copy_out::copied_out` (reverted, not in the tree): `far brick ∪ needle`
at `Dual64`, both operands finished first, copies out 3 times inside
`topo::union`, 2 in its role reads and 1 at the result's finish, and
once more at each operand's own finish. The row's figure of 6 per
Boolean, 5 of the same operand, was not reproduced; whether it is stale
or was counted over a different path is for whoever takes this row.

## Closed (2026-12-24, tracker clean-up): merged into `a-finished-body-hands-its-dual-body-to-every-reader-through-deref`

The survivor says that its change closes this one: once each reader names `dual()` or `base()`, the role readers take the base and copy nothing.
