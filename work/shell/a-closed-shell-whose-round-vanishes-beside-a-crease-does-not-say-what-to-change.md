---
id: a-closed-shell-whose-round-vanishes-beside-a-crease-does-not-say-what-to-change
kind: issue
title: Shelling a round that the thickness leaves no arc of, beside a creased wall, refuses without saying what to change
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [a-box-with-rounded-bottom-edges-cannot-be-shelled-open]
---

## Finding

A bar whose section is 3 deep, with one corner rounded at radius 1. The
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

The words are `ReplaceFaceError::TogetherAxialEdge`'s
(`crates/topo/src/replace_face.rs`), from the `offset_axial_edge_window`
decision in `crates/topo/src/offset_axial.rs`. The door does not know that it
is making a wall, so the advice is `shell`'s to add, as it does for a radius
that the wall uses up (`ReplaceFaceError::Offset`).

## Done when

The refusal names the face that the thickness uses up, and says to use a
thinner wall.
