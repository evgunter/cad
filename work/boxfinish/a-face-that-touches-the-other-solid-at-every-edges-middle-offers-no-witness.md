---
id: a-face-that-touches-the-other-solid-at-every-edges-middle-offers-no-witness
kind: issue
title: A face whose every edge touches the other solid at its middle offers no witness of its side, so a two-arc plug in a square hole refuses
status: open
opened: 2026-12-28
priority: P1
cost: M
---

**The document** (`f64`, default ε). A frame, the square `|x|, |y| ≤ 2.5` less the square `|x|, |y| ≤ 1.2`, `z` in
[1, 2]. A plug, the disc of radius 1.2 about the origin, `z` in [1, 2], its circle in **two** arcs from azimuth 0
(`sweep::test_support::cylinder_of_arcs_at(2, ..)`), united with the frame. A plate, `|x|, |y| ≤ 3`, `z` in [0, 2], its
top flush with theirs.

lump ∪ plate and plate ∩ lump refuse `SectionLoopUndecided`, in each of 20 orders of the join's segments. So does the
plug standing out of the plate's top (`z` to 2.5), and the plate they stand on (`z` in [0, 1]). With the circle in four
arcs the flush ones build: 72, and 4 · (2.5² − 1.2²) + 1.44 π.

**Why**, by reading. Between the hole and the plug lie four floors, in one face or two. Each arc is a touch at both ends
and at its middle, and each side of the hole at its middle. `stands`' candidates for a face's side are its vertices, its
edges' middles, the middles of two vertices, and a line run inward from an edge's middle
(`crates/topo/src/stands.rs`, the module's rungs). The last starts at the touch, where the face has no width. With four
arcs an arc's middle is off the hole.

`chord_join`'s `ring_edge_points` met the same poses and asks a point off the middle too (`INSIDE_A_SEGMENT`).

**Done when** the document builds in every order. An inward line from a second point of each edge, off the middle, after
the first ones, is the cure to try. Every other reader of the ladder pays for it only where the first ones say nothing.
