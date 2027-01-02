---
id: a-face-between-a-hole-and-a-plug-that-touches-its-sides-is-refused-for-a-ring-that-meets-its-outline
kind: issue
title: A plate united with a plug and a frame that touch along lines refuses, since the floor between them keeps the plug's outline as a ring that meets its own outer loop
status: dispatched
opened: 2026-12-25
priority: P1
cost: H
---

**Found** by the review of PR 11167, whose generator puts frames and plugs
inside each other (`inset`, on `review/fate-cut`), and reduced here. `f64`,
default ε.

**The document.** A frame, the square with corners `(±2, 0), (0, ±2)` less
the one with corners `(±1.5, 0), (0, ±1.5)`. A plug, the square with corners
`(±0.75, ±0.75)`: each is the middle of a side of the hole. Both `z` in
[1, 2], united in either order. A plate, `x` and `y` in [-3, 3].

| | plate `z` in [0, 1], they stand on it | plate `z` in [0.5, 2], they are flush with its top |
|---|---|---|
| lump ∪ plate, either way round | refuses | builds |
| lump ∩ plate, either way round | empty | builds |
| lump ∖ plate | builds | empty |
| plate ∖ lump | builds | refuses |

A refusal is the same on main (838908d89d) and on PR 11167's head,
`RingHomingAmbiguous`, and there four of those that build here refuse too.
With `ChordJoiner::rehome_rings` placing the plug's ring it is

    ResultInvalid: RingMeetsOuter { .., contact: VertexOnEdge { .. } }

for the union, and `contact: Vertex` for the difference.

**Why.** The floor between the hole and the plug is four triangles that touch
at the plug's corners. The join leaves it one face, the hole's outline
outside and the plug's as a ring that touches it at four points. In the
union the hole's edges have no vertex there: the plug's corners touch the
frame's side faces inside, the lump keeps that contact between two of its own
faces, and the join takes no site from it. The body's rule is that a ring
does not touch its outer loop, so the result is refused, and rightly.

**A user meets it** with any boss that touches the walls of a pocket along
lines.

**Done when** the four refusals build, with the floor divided where the ring
touches its outline: at the vertex where both have one, and at one put into
the outer edge where it has none. The volumes are 41.75 and 48.25.

## 2027-01-02: the unions build, and the differences are left

On main at 08cc072b764 `lump ∪ plate` of the table builds, either way round, at 41.75. `plate ∖ lump` refuses still, whichever
way the lump was united, and says

    ResultInvalid: PinchCornerCrossed { .. }

at the plug's corners. What is left to do is that one, at 48.25.

**More of them, of plugs with curved sides:** P ∖ L of `arcplug` 48, 64, 124, 132, 136, 139 and 276, L the lump and P the
plate, which they are flush with the top of (the generator is `crates/sweep/examples/ring_hunt.rs` on
`review/ring-goes-with-its-partner`). They refused `RingHomingAmbiguous`, and refuse as here now that a segment on an arc places
its ring.
