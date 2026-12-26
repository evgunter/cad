---
id: a-closed-shell-whose-round-vanishes-beside-a-crease-does-not-say-what-to-change
kind: issue
title: A flat or a round that the wall thickness uses up refuses the shell with "There is no way through yet", where a thinner wall builds
status: review
opened: 2026-12-24
priority: P1
cost: M
refs: [a-box-with-rounded-bottom-edges-cannot-be-shelled-open]
branch: shell/round-used-up
pr: 10982
---

## Finding

The class is any face whose neighbours move in past each other, so that the
offset leaves it no width. Two shapes show it.

**A flat beside a round.** A block 60 long, 30 high and `d` deep, some of its
edges rounded at `r = 4`, shelled closed at `t`. The flat between the round
and the far wall is `d - r` wide, and the far wall moves in by `t`. Six
selections of edges, four depths from 4.5 to 6.5 and five thicknesses from
0.4 to 2.2 (120 blocks):

- where `t < d - r`, all 66 build, each to its closed volume;
- where `t > d - r`, all 54 refuse, and they are right to: the cavity has no
  such flat. 18 say "an edge whose moved ends read as one point of its curve,
  or in reverse, so it has no forward span left. There is no way through
  yet". 36 say "the moved faces could not be put onto their offset surface:
  edge ...'s description does not certify: this edge's parameter interval
  runs backwards by ... m".

"There is no way through yet" is false: a thinner wall is a way through.

**A round beside a crease.** A bar whose section is 3 deep, with one corner rounded at radius 1. The
round starts smoothly on the bottom wall and turns through 10 degrees, then
meets a flat side at a crease of 80 degrees. Shelled closed at 0.2:

> a face could not be offset inward: an edge of the body cannot follow the
> offset: an edge whose moved ends read as one point of its curve, or in
> reverse, so it has no forward span left. There is no way through yet

At 0.05 it builds. The round runs `sin 10° = 0.174` along the bottom wall,
and the side moves in by `t`, so from `t = 0.174` on the moved side meets the
moved bottom wall before the round starts, and the cavity has no round. The
refusal is right that this offset keeps the body's edges. It does not say
which face ran out, or that a thinner wall builds.

The first words are `ReplaceFaceError::TogetherAxialEdge`'s
(`crates/topo/src/replace_face.rs`), from the `offset_axial_edge_window`
decision in `crates/topo/src/offset_axial.rs`. The second are the general
door's, whose re-certification is the first to read the reversed edge. The
offset door does not know that it
is making a wall, so the advice is `shell`'s to add, as it does for a radius
that the wall uses up (`ReplaceFaceError::Offset`).

**A flat beside a chamfer** shows it at the third door, where every face is
flat: a bar 1.2 deep with a chamfer of 1, shelled at 0.15, refuses with "this
edge's parameter interval runs backwards by 0.0121 m".

The refusal was also about the wrong face in most of these: an end cap or the
top, and not the flat that ran out.

## What `shell/round-used-up` changes

All three doors read whether a moved edge's corners reach or pass each other,
and refuse with `ReplaceFaceError::MovedCornersPass`. It carries the face that
is left no width, found by its corners going round the other way once moved
(`replace_face::used_up`), and `ShellError::Face` is about that face:

> a face could not be offset inward: a wall this thick leaves the flat face,
> 0.0005 m across, no width: the walls on either side of it meet across it.
> Recourse: use a thinner wall

Rows: `shell_rounded_box::*_that_the_wall_uses_up_is_named`.

## Done when

Both shapes refuse with a sentence that names the face the thickness uses up
and says to use a thinner wall, from any door.
