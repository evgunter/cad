---
id: a-rest-at-a-point-where-the-same-two-solids-overlap-is-not-a-contact-of-its-own
kind: issue
title: A solid that sinks into another and rests on it at the same point is said to overlap there only: the rest keeps the overlap loud and is no contact of its own
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## Finding

The census records a touch between two overlapping pieces where it reads
their materials apart beside it (`record_at_rest`,
`crates/topo/src/census.rs`). That reading (`read_touch`) takes the whole
of both solids at the point, one verdict for every touch there. So where
one solid is pinched, and one of its parts sinks into the other solid at
the very point or line where its other part rests on it, the verdict is the
overlap's, and the rest is not recorded.

It is not silent: the touch stays evidence of the overlap, and keeps it
loud, so a `Gap` over the overlap does not quiet it. What is missing is the
contact's own finding, and a record for a later operation to carry.

Pinned in `crates/editor-core/tests/intent_s5_c_quietable.rs`, the bridged
halves of `a_wedge_resting_beside_a_sunk_foot_is_a_contact_of_its_own` and
`a_corner_resting_beside_a_sunk_block_is_a_contact_of_its_own`. With the
two parts separate solids, each rest is a contact of its own.

## Owed

A reading of the touch by the part of the solid that the touching cell
bounds, and not by all that the solid has at the point.
