---
id: opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth
kind: issue
title: Opening a planar extruded wall that meets a fillet's cylinder tangentially refuses TogetherAxialCorner at the axial azimuth gate
status: dispatched
opened: 2026-12-06
priority: P0
cost: H
branch: shell/tangent-rim
---


A shell that opens a planar side wall of an extrusion, where that wall
meets a fillet's cylinder tangentially, refuses:

```
NodeError { kind: Shell(Face { face: FaceKey(3v1), error: TogetherAxialCorner {
  vertex: VertexKey(2v1), surfaces: 3,
  what: "the plane parallel to the axis does not cut this corner's circle
         transversally, so its azimuth is not determined" } }) }
```

The refusal comes from `topo::offset_axial`'s azimuth gate
(`crates/topo/src/offset_axial.rs:2055-2062`, `offset_axial_azimuth`).
The wall is tangent to the fillet's cylinder along their shared edge.
The cylinder's offset circle at that corner is radius 0.49 about the
same axis, and the wall's plane `x = 2` is tangent to the radius-0.5
circle, so it either grazes the offset circle or misses it. The gate
measures the two roots' separation `2ρ·sin Δ`, finds it at or below
the band, and refuses. Unlike the pair solve's tangency fallback
(`tangent_foot`, in `axial-corner-nearly-tangent-refusal-has-no-row`),
this step has none. It is not settled here what the corner should
become: the open wall's boundary on the offset cylinder, or a
recognised "the opening runs into a tangent blend" class.

**Fixture.** The square from `(0, 0)` to `(2, 2)`, with its corner at
`(2, 0)` filleted at radius 0.5:

```
at(0,0).toward(1,0).line(1).fillet(0.5).toward(0,1).at(2,0.5).line(1.5)
  .line_to(0,2).line_to(Start)
```

Extrude it by 1, then shell it by 0.01 with the right wall open (the
`line(1.5)` step's `Leg`, from `(2, 0.5)` to `(2, 2)`). It is
`corner(true)` in `crates/editor-core/tests/edit_set_program.rs`,
and `a_fillet_inserted_before_a_kept_leg_renames_nothing` there builds
it. That test asserts only the names: it states the class and points
here instead of asserting that the shell evaluates.

No row covers it. The dome rows (`shell-of-a-tangent-dome-refuses-at-the-axial-corner`,
`opening-a-tangent-dome-ties-at-the-lift`) are revolve tangencies.
`axial-corner-nearly-tangent-refusal-has-no-row` is the pair solve's
other refusal, and it says no reaching row exists.

**The item.** Decide what an opened wall tangent to a kept blend
should build, and either build it or refuse it with a class whose
words name the tangent blend, rather than the azimuth. Once the test
evaluates the shell, it gains the assertion.

## What the refusal was

The refusal above names `ShellError::Face`, which is the closed cavity's
step and not the opening's: with no wall open the same block was refused
too. A solid with one round is axial about it, and the azimuth step now
reads a wall that touches the round along the corner's own edge as keeping
its azimuth, so the closed shell of a block with one vertical edge round
builds, and so does opening a face that touches no round
(`one_vertical_edge_rounded_shells_open` in
`crates/sweep/tests/shell_rounded_box.rs`).

What is left is the item: the opened wall itself. The lift puts the cavity's
wall back at `x = 2`, where the round's offset, radius `r - t` about the same
axis, tops out `t` short of it, and refuses as a moved surface that only
touches its neighbour. A side of a box with all four vertical edges round,
and the top of a box with all twelve, are the same case
(`a-box-with-rounded-bottom-edges-cannot-be-shelled-open`, "What is left").

## 2026-12-25: what is left of it once walls end square

The definition answers what it should become (O4, *Opened*): the opened
wall has no thickness, and the cylinder and the caps end square beside it. The
top of a box whose edges are all rounded opens on it. **This fixture still
refuses**, now `OpenFaceRimNotExpressible`, "the end of a wall beside it does
not cross the edge that wall has with the next one". So does any box with only
its upright edges rounded, opened at a side.

At the corner `V = (2, 0.5, 0)` the opened wall `x = 2` runs smoothly into the
cylinder and squarely into the cap `z = 0`. The cylinder's end is in the plane
`y = 0.5` and the cap's in `x = 2`. The cap's moved edge with the cylinder is
the circle of radius `0.5 - t`, which stops `t` short of `x = 2`, so the cap's
end never crosses it.

**The body to build**, worked by hand: the cap's wall is a slab up to `x = 2`,
and the cylinder's end stands on it. With `Q = (2, 0.5, t)` on the opening's own
edge along the cylinder and `P = (2 - t, 0.5, t)` where the moved edge ends:

- that edge is split at `Q`. From `V` to `Q` it is between the cylinder and the
  cap's end, and beyond `Q` between the cylinder and its own end;
- `QP` is between the cylinder's end and the cap's inner side;
- there is no step face.

So the corner is one where an end meets the next wall's **end** and not its
moved edge. `rim::corner` (`crates/topo/src/shell/rim.rs`) has no such case.
