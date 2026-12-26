---
id: a-point-or-direction-family-is-read-at-an-index-key
kind: unit
title: A step's point or direction is read from a family at an index key, as P[(k + 1) mod N]
status: parked
opened: 2026-12-26
priority: P1
cost: M
blocked_on: [a-profile-point-argument-holds-one-point2-variable, a-director-holds-one-direction2-written-as-an-angle-or-a-ray]
parent: a-profile-cannot-refer-to-its-own-earlier-parts
---

A ring's corners are a family of points, and each copy ends at `P[(k + 1) mod N]` (PATHS §2 *Composition*, Ev on `[ev]` PR 11422). DESIGN `[repetition]` and `VARIABLES.md` VR3 and VR4 admit such a read. The code does not have it, as both designers on that PR read it (read, and not run):

- Only a body's read carries a key (`BodyRead { read, at }`, `crates/editor-core/src/operand.rs`). A 2-D point's and direction's read gains one.
- A binder may already yield a point: `Doc::yield_rule` asks for no kind. Check it.
- **A family read whole at a one-point seat has to refuse.** `Doc::read_fault` refuses that only for a `Body`, so a bare `P` outside the braces would pass.
- `P[0]` reads no index, so it is legal outside the braces.
- A key that leaves the range is unresolved and typed.
- `[repetition]` says that a binder with no yield is refused, though a block's index usually yields nothing. Say in that text that a block is a use of its index.

`work/repeat/a-ring-closes-each-k-from-its-start-point.md` waits on this.
