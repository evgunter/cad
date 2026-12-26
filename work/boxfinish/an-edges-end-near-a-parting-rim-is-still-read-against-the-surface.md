---
id: an-edges-end-near-a-parting-rim-is-still-read-against-the-surface
kind: issue
title: At a junction whose two surfaces meet at its rim alone, an edge's end near the rim is still read against the other surface
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
---

**Found by the review of PR 10971**, which reads a curved edge against the rim where the
rim parts the two faces (`off_the_rim`, `crates/topo/src/boolean/reduce.rs`). The rule
holds of every edge of either face. The code applies it to less.

1. **An edge's end is still read by its side of the other surface** (`covered_ends`). An
   end a little off the rim is within the band of that surface, or in its gap, though no
   point of the face but the rim's is on the other face. A rod or a ball cut 5e-5 to 1e-4
   off the rim refuses `Escalated` in all six operations, with the change and before it.
   With the ends not read, 28 of the 36 refused operations on a ball cut 1e-4 off answer
   rightly and 8 still refuse. All 24 on a cut rod, one cut on a slant from below among
   them, refuse either way: something else stops those. An end on the rim still has to be recorded against the other face
   (`an_edge_that_leaves_a_junctions_rim_has_its_foot_recorded`). So the question to ask of
   an end is whether it is on the rim, which the reading against the rim already says.
2. **Done 2026-12-25**: only the arm for a circle or an ellipse asked it, and a straight edge
   and a spline were read against the surface whole. Every kind of edge is now read against
   the rim, at any rim of two walls about one axis. A rod drilled just under its rim still
   leaves 65 to 101 readings open in a union, and none is this one: they are made where a
   point is placed in the bore's or the drilled wall's region (`CompositeRead::PastTheBand`,
   `RootOn`, and the readings of a path's ends).
3. **A ball with a dimple 1e-4 off the rim** refuses `CurvedPierceUnsupported`. Not
   traced.

The poses are `win`, `drill` and `dimple` in `probes/review-half-ball/half_ball_probe.rs`
on `review/half-ball` (f32cb91c781).

**Closes when** those poses build at `f64` with their closed form's volume, or refuse for
a reason that is not this one.

## Read 2026-12-26 (nothing run)

Is "which ends are on the rim" already at hand where the ends are read? Yes, and it is thrown away.
`span_on_locus` answers `LocusMeetings::Points { inside, ends }`
(`crates/topo/src/tangent_line.rs`), where `ends` are the ends of the edge that a meeting is at.
`off_the_rim` (`crates/topo/src/boolean/reduce.rs`) matches `Points { inside, .. }`, keeps the side
alone, and calls `covered_ends`, which reads both ends again by `implicit_residual` against the
surface (`VertexFaceRead::Covered`).
Next step: carry `ends` out of the climb and give it to `covered_ends`. Two things to settle there:
`vertex_on_curved_face` takes the margin of the reading it replaces, and two parents may answer
with different `ends`, while the climb compares sides only. `covered_ends` has another caller, with
no rim, which keeps the reading it has.

## Done (2026-12-25)

**Part 1.** `off_the_rim` asks of an end whether it is on the rim, which its reading
against the rim's circle already said. An end off it is off the other carrier, however
near. A face is asked also where no side of the other carrier is read of it, since no
end is placed by that side any more. Both of an edge's faces are asked, and an end on
either's rim is on the rim.

**Part 3** had the same cause. The dimple's edge had its ends read in band, was left to
its crossing reading, and that refused `CurvedPierceUnsupported`.

Every `win` and `dimple` pose that can be set up builds in all six operations with its
closed form's volume. So did the four `drill` poses, with this change on main of
2026-12-25 (9604c3f0a56). Since PR 11053 the rod's own drilling panics in builds with
debug assertions, before it gets here
(`work/attempts/a-rod-less-a-cross-pin-panics-in-debug-where-a-ring-path-search-leaves-a-box-reading.md`).

What a cut this near still leaves open is another reader's
(`work/boxfinish/a-short-edge-off-a-rim-has-its-side-read-at-its-far-vertex.md`).
