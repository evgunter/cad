---
id: a-round-boss-that-touches-a-wall-of-its-pocket-along-a-line-refuses
kind: issue
title: A round boss that touches a wall of its pocket along a line refuses, and so does a flat one whose touch lies on a seam of a round floor
status: open
opened: 2026-12-27
priority: P1
cost: H
refs: [a-face-between-a-hole-and-a-plug-that-touches-its-sides-is-refused-for-a-ring-that-meets-its-outline]
---

**What stays refused** of the bosses that touch a wall of their pocket along a line, now that a planar floor is
joined and divided where its loops touch (`crates/topo/src/boolean/loop_touch.rs`).

1. **A round boss.** A frame's hole with four flat sides and a round plug that touches the nearest one, 73 drawn at
   random. Standing on a plate, each refuses `ResultInvalid { RingMeetsOuter }`: the circle and the side touch inside
   both, at no vertex, and no record names the point as one of a vertex, so the step has none to join. Cut from a
   plate or through it, each refuses `ToolSeatUnread` (and a plug whose own seam is the line of touch
   `EdgeInFace { gap: Tangent }`: a wall tangent to the face it lies in leaves a cusp each side, whose parting is not
   built, `boolean/slit.rs`).
2. **A flat boss on a round floor, where the touch lies on the floor's seam.** A rod of radius 3 along `x`, a square
   frame about its top and a square plug that touches the frame's sides on the line `y = 0`, where the rod's two arcs
   end: `VertexReadTwice`, united and subtracted. Moved off the seam by 0.37 both build, at each number of touches from 0 to 4.

A loop on a curved face that touches another of its face with a record is not joined either: the step reads planar
faces alone. No document is known that comes to it, since a lump that runs into a round floor is cut there by the
join, which puts the touch's vertices on the seam.

**First step**: the round boss on a plate. A vertex put on both edges at the point of touch, from the record of the line
between the two walls, gives the step its two corners; which way each goes is a reading of two bends.

**Done when** the 73 build, standing on a plate and cut from it.
