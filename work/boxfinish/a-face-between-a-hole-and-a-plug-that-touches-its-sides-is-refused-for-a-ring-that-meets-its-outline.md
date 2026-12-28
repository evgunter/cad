---
id: a-face-between-a-hole-and-a-plug-that-touches-its-sides-is-refused-for-a-ring-that-meets-its-outline
kind: issue
title: A plate united with a lump whose parts touch along one line refuses, since the floor between them keeps one part's outline as a ring that meets the other's
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-27
branch: boxfinish/a-face-whose-loops-touch-is-divided-there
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

**Closed.** One touch is enough to refuse, with no other to divide the floor: the two loops meet. The result's touches
are taken one by one after the partings (`crates/topo/src/boolean/loop_touch.rs`): two loops that touch are joined at
the point, and a loop that touches itself divides the face where it falls apart. All four refusals build, 41.75 and
48.25 among them, and so do bosses that touch each other, three loops at one point, and a plug cut through the plate.

What stays refused has rows: the names of a lump that is cut out whole
(`a-lump-whose-parts-touch-has-no-names-once-it-is-cut-out`; its body builds), a round boss, and a flat one whose touch lies on a round floor's seam
(`a-round-boss-that-touches-a-wall-of-its-pocket-along-a-line-refuses`), and two parts that touch corner to corner and are
cut from a plate (`a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges`).
