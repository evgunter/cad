---
id: a-round-boss-that-touches-a-wall-of-its-pocket-along-a-line-refuses
kind: issue
title: Two solids joined by the touch of a round part and a flat one alone refuse on a plate, and so does a lump whose touch lies on a round floor's seam
status: parked
opened: 2026-12-27
priority: P1
cost: H
blocked_on: [a-face-in-anothers-notch-is-not-shown-clear-of-it]
refs: [a-material-crescent-tangent-line-builds-two-coincident-cusp-edges, a-face-between-a-hole-and-a-plug-that-touches-its-sides-is-refused-for-a-ring-that-meets-its-outline]
---

**What stays refused** of the lumps whose parts touch along a line, now that a planar floor is joined and divided
where its loops touch (`crates/topo/src/boolean/loop_touch.rs`), at a point inside two edges too.

1. **A frame and a round plug that nothing but the touch joins.** The two are one lump of two solids. United with a plate,
   either order, 73 of 73 drawn at random refuse `JoinedTouchUnsettled`: the floor comes out right, and then an
   operation that makes one solid of two has to part every two faces of theirs or have a tie for them. The frame's top
   and the plug's far half wall, whose rim lies in the plane of that top inside its hole, are parted by no reading:
   `work/selftouch/a-face-in-anothers-notch-is-not-shown-clear-of-it.md`. With both under one lid, so that the lump is
   one solid, or with the plug set in a pocket on the plate, all build. **The document**: a frame `[-2,2]²` with the hole
   `[-1,1]²`, z 1 to 2, and a rod of radius ½ about (0.1, 0.5), z 1 to 2, on a plate.
2. **Flat parts on a round floor, where the touch lies on the floor's seam.** A rod of radius 3 along `x`, a square
   frame about its top and a square plug that touches the frame's sides on the line `y = 0`, where the rod's two arcs
   end: `VertexReadTwice`, united and subtracted. Moved off the seam by 0.37 both build, at each number of touches from 0 to 4.

A loop on a curved face that touches another of its face with a record is not joined either: the step reads planar
faces alone. No document is known that comes to it, since a lump that runs into a round floor is cut there by the
join, which puts the touch's vertices on the seam.

**Done when** the 73 build, and so does the lump on the round floor's seam.
