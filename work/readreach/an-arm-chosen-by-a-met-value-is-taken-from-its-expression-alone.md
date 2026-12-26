---
id: an-arm-chosen-by-a-met-value-is-taken-from-its-expression-alone
kind: issue
title: An arm chosen by a value that two readings were met for is taken from the expression alone, not from the narrower number
status: open
opened: 2026-12-26
---

ERROR-DESIGN E12: a choice of arm over a box is read on the value's own
interval met with an enclosure of its expression. The read door's walk
(`walk` and `node`, `crates/geom-core/src/sym/read.rs`) takes an arm from
the selector's expression only. The two differ where the selector's number
is narrower than its expression reads, which is what
`Real::meet_readings` makes: the number is the meet of two readings, and
the node is the first one's.

Example (from PR 11645's review). `met` is `y² − 2y + 1.02` met with
`(y − 1)² + 0.02`, over `y ∈ [0, 2]`: its number is `[0.02, 1.02]`, above
zero, and its expression straddles. `met.select_le_zero(1000, x) − x` over
`x ∈ [0, 1]` has ends `[−0.5, 1]`, and every member is 0. Sound, and wider
than the rule asks.

**Production reaches it**, by reading:

- `crates/geom-brep/src/props/cone_shape.rs:165-177`: the anchor's radial
  part is met entry by entry, and its norm `rho` is the selector of `pick`.
- `crates/geom-brep/src/pcurve_cache.rs:10410-10428`: `along` and `radius`
  are met, and the bounds built on them are the operands of a `min`.

At `nearer_by_belly` (`crates/geom-brep/src/curve_pair/pose.rs:4177`) and
`topo`'s wall arc (`crates/topo/src/shell.rs:5904`) the met value is an arm
and not the selector. Not measured: whether any of them reads an arm open
that its number decides, or what a verdict loses by it. A met value under
any other operation is read by its expression there too, so a walk that
knew a node's number would serve more than arms. The walk is keyed by node,
and a met value shares its first reading's node, so it does not know it.
