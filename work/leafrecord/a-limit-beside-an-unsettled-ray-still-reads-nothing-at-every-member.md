---
id: a-limit-beside-an-unsettled-ray-still-reads-nothing-at-every-member
kind: issue
title: Where one ray met a limit and another did not settle, the point's reading ends as reading nothing at every member, so a sliver beside it still ends the leaf
status: open
priority: P2
cost: M
opened: 2026-12-23
---

Left by PR 10041 (read, not measured on a body).

A ray that met a limit ends its attempt `AttemptEnd::Unread`, the claim
that nothing is there to read at any member of the box
(`crates/topo/src/ray_walk.rs`, `ending_of`). Two sites rank such a limit
over a reading beside it that only did not settle, and hand on the limit
alone:

- `missed_side` (`crates/topo/src/solid_contain.rs`): one aimed ray met a
  limit, another ended `SetAsideWhy::Unplaced`;
- `unread_crossing`, same file: one face of a shared carrier blocked the
  ray, another stopped on no margin.

A narrower box may settle the second reading, and the claim says it
cannot. It matters only where another ray of the same walk ended on a
sliver no box moves: the question's escalation is then terminal, and the
driver refuses the leaf where it might have split it. The direction is
safe: a certificate lost, never a wrong one. For a kept sliver, PR 10041
drops the claim (`RayFault::beside_unsettled`); a limit has no margin to
drop it from.

**Ask.** Let a fault carry that a reading beside it did not settle, so its
attempt ends `Unsettled` and its refusal still names the limit. The cost
is `RayFault::Blocked`'s payload and its sites.
