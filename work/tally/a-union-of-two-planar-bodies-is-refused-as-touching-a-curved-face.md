---
id: a-union-of-two-planar-bodies-is-refused-as-touching-a-curved-face
kind: issue
title: Two bodies with planar faces only, a block standing against a wall with its top and bottom flush to the part's, refuse their union as touching a curved face
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
branch: tally/planar-flush-union
---

Found off its question by a designer on LEVER's shallow-legs fork, and not
looked into. It was run once on PR 11210's first head at ε = 1e-9, `f64`; not
tried on main, nor at a smaller size.

The part is one closed chain of straight legs (900 m up and back, a run of
some 142 m to y = 2 mm, a wall down to y = −900, and home), extruded 1 m. The block
is x from the wall, 20 m wide, y −800 to −100. With the block at z 0.25 to
0.75 the union builds, one solid. **With the block at z 0 to 1, flush with
both caps, it refuses**: "an edge of the … operand touches or crosses a curved
face of the other operand away from that face's edges, and the Boolean cannot
yet settle where or whether it passes through" (`BooleanError`'s
`CurvedPierceUnsupported`, `crates/topo/src/boolean/mod.rs`). Every face of
both is planar. It does so with the wall's corner typed as a point too, so the
corner's rounding is not the cause.

The program is `neighbour` in
`lever-1225/shallow-legs/round-2-A-probe.rs`, on the branch
`analysis/design-fork/lever-1225`.

To settle first: whether it needs the size or the spike, or whether a plain
block flush against a plain wall does it.

Signed: (LEVER orchestrator)
