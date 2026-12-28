---
id: the-booleans-readers-of-a-cones-apex-take-its-half-from-an-edges-slope
kind: issue
title: The boolean's readers of a cone's corner at its apex take the half from the way an edge leaves it, which a spline does not certify
status: open
opened: 2026-12-28
priority: P1
cost: M
refs: [a-cones-apex-is-read-on-the-half-its-seams-slope-points-at]
---

## Finding

`ConeApex::nappe_axis` and
`ConeApex::onto_nappe_of` (`crates/topo/src/sector_face.rs`) turn the cone's axis,
or a ruling, toward a direction `like`, "a ruling the face leaves the apex along".
Their callers hand them a sector's `start`, which is the way an edge leaves the
apex. On a spline nothing certifies that, and it may point at the other half, as
[tier 3′'s own reader](a-cones-apex-is-read-on-the-half-its-seams-slope-points-at.md)
found. The callers:

- the boolean's fans (`boolean/fan.rs`: `nappe_offset`, the sector's sides, the
  one-cone ladder, a section's rulings);
- the splitter's ruling at an apex (`chord_join.rs`, `sector_shape.rs`);
- the star walk's divider (`star/walk.rs`), through `ConeApex::ruling_from` and
  its sweep's frame.

## Tried (2026-12-28, the apex branch at `6c2d6fd1a37`, ε 1e-9 and 1e-6)

The cone of `census::apex_seam_rows` (80.2° at the half-angle, 0.1 high, apex at
the origin, opening up) with its seam straight, 5.7° (0.1 rad) off and 14.3° (0.25 rad) off its ruling,
against each of eleven bodies through its apex: its own straight copy, one with
its seam aside, one turned over, one tipped by 5°; and boxes with a face, a corner
or an edge at the apex, above, below and about it. Each of the four operations.

| The seam | What the operations say |
|---|---|
| straight | right volumes, but for the turned-over union, which refuses |
| 5.7° off, on its own half | the same volumes, but that four pairs refuse outright: the straight copy, the tipped cone, and two boxes with a corner or an edge at the apex and a face along the seam |
| 14.3° off, toward the other half | **ten of the eleven pairs refuse**, in every operation. The turned-over cone answers as with a straight seam |

**No operation built a wrong body.** That is what was tried, and not an argument.
A wrong half read here would place a point on the wrong side, and end in a body of
the wrong region that is valid in itself. Tier 3′ and the at-rest gate ask whether
a body is valid, and not whether it is the one asked for, so neither would see it.
Today every such pair refuses. The refusals were not traced to the readings above:
they come from several doors (`CurvedPierceEscalated`, `SplineCrossingUnsettled`,
`JoinDesync`, `Escalated` at `Crossing(OnEdge)`), and a spline near an apex may stop
some of them whatever half is read, as the 5.7° seam stops four.

**Which door shows it first.** The vertex-in-face door, on the plainest of them: the
cone standing by its apex on a block's top face (`brick((-1, 1), (-1, 1), (-1, 0))`,
the union). With the seam 14.3° off it refuses `Escalated`, `Crossing(OnEdge)`, and
with it straight it builds, 4.0352 in volume.

**What reaches it.** A section through an apex is a pair of rulings, so lines, and
the import leaves no spline there. It takes an operand made through the API's edge
door.

**The cure** would be the same reading: the face's half from its corners
(`offset_nappe::face_nappe_reading`), handed to the sector with its cone.
