---
id: a-union-of-two-planar-bodies-is-refused-as-touching-a-curved-face
kind: issue
title: Two bodies with planar faces only, a block standing against a wall with its top and bottom flush to the part's, refuse their union as touching a curved face
status: closed
opened: 2026-12-25
closed: 2026-12-26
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

## Measured on main, 2026-12-26 (23036757e, `f64`, ε = 1e-9)

**It takes the size alone.** A box 871 m by 900 m and a box flush against its
wall at both caps, or at one, refuse as the spiked part does, in both orders.
At z 0.25 to 0.75 they build. The same scenes scaled to 1, 10, 30, 100 and
300 m of wall build at their closed-form volumes, with the spike and without.

## Closed

**Two changes close this.** Main took the row's scene before this PR landed: at
0d9b6117f it builds with main's own reach, and a plain block, two halves of the box
and a disc of 400 m do too, though they refused at 23036757e. Not bisected; the work
that reads an edge of a glued face on its partner's plane by the record landed in
between. The reach below was the cause as measured, and it still refused what no
record answers for: two frusta of one cone 880 m tall, and a ring 700 m in radius
cut flush with its equator. Those build now.

An edge that lies in the other body's cap is read against that cap's plane,
from the point the plane stores, by `within_reach`
(`crates/geom-brep/src/curve_face/pose.rs`). It refused a lever past 1 km, as
a limit of the kernel (`PastReach`). The planar lane reports any such limit as
`CurvedPierceUnsupported`, whose sentence named a curved face.

The reach is now the session box's diagonal (3,464 m), which is the farthest
two points of the box stand apart and the least rounding reach of an admitted
run. The lever is the farthest that the edge's cover stands from the stored
point, where it was a coordinate of the edge's middle plus half its arc. The
sentence says "a face". Pinned by
`crates/sweep/tests/bodies_flush_at_the_size_of_the_box.rs`.

A surface stored farther off than the diagonal is still refused:
`work/curve/the-reach-doors-read-the-session-box-until-the-rounding-reach-is-handed-down.md`.
