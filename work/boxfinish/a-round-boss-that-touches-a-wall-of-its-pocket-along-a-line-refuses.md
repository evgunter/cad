---
id: a-round-boss-that-touches-a-wall-of-its-pocket-along-a-line-refuses
kind: issue
title: A lump with a round part that touches a flat one along a line refuses on a plate, and so does one of flat parts whose touch lies on a round floor's seam
status: open
opened: 2026-12-27
priority: P1
cost: H
refs: [a-face-between-a-hole-and-a-plug-that-touches-its-sides-is-refused-for-a-ring-that-meets-its-outline]
---

**What stays refused** of the lumps whose parts touch along a line, now that a planar floor is joined and divided
where its loops touch (`crates/topo/src/boolean/loop_touch.rs`).

1. **A round part against a flat one.** A frame's hole with four flat sides and a round plug that touches the nearest
   one, 73 drawn at random:

   | | refuses | with |
   |---|---|---|
   | the two united, then stood on a plate, either order | 73 of 73 | `ResultInvalid { RingMeetsOuter }` |
   | the two united, then cut from a plate or through it | 73 of 73 | `ToolSeatUnread` |
   | the plug cut from a plate that the frame was cut from, or through it | 73 of 73 | `ResultInvalid` |
   | the plug set in a pocket that the frame makes on the plate | builds, 73 of 73 | |

   The circle and the side touch inside both, at no vertex, and no record names the point as one of a vertex, so the step
   has none to join. A plug whose own seam is the line of touch refuses `EdgeInFace { gap: Tangent }` where it is cut: a
   wall tangent to the face that it lies in leaves a cusp each side, whose parting is not built (`boolean/slit.rs`).
2. **Flat parts on a round floor, where the touch lies on the floor's seam.** A rod of radius 3 along `x`, a square
   frame about its top and a square plug that touches the frame's sides on the line `y = 0`, where the rod's two arcs
   end: `VertexReadTwice`, united and subtracted. Moved off the seam by 0.37 both build, at each number of touches from 0 to 4.

A loop on a curved face that touches another of its face with a record is not joined either: the step reads planar
faces alone. No document is known that comes to it, since a lump that runs into a round floor is cut there by the
join, which puts the touch's vertices on the seam.

**What the readers would need.** Two corners are not the case here: the circle and the line leave the point along one
direction each way, so which of the two is inside is a reading of their bends, and the floor between them has a cusp each
side, which tier 3 admits only as a stored tangency (`crates/topo/README.md`, the wedge of zero). So it may be a design of
its own. **First step**: the two united on a plate, with a vertex put on both edges at the point of touch from the record of
the line between the two walls.

**Done when** each row of the table builds.
