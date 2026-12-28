---
id: a-ball-notched-to-three-quarters-loses-a-face-that-is-in-band-of-its-notchs-floor
kind: issue
title: A ball whose wall turns three quarters round at a notch refuses with JoinDesync against a face within the band of the notch's floor, since a corner with an edge in the plane is not read past it
status: open
opened: 2026-12-28
priority: P2
cost: E
---


Found by a run for the review of PR 11970 (2026-12-28), ε 1e-9, on main at ee765e78084.

## The pose

The ball of radius 1 about the origin, less the box `x` 0 to 2, `y` -2 to 2, `z` from `h` to 2. Where the
notch's floor and its side `x = 0` meet the ball, the ball's wall turns three quarters round, and its one edge
there is the circle of radius `ρ` that the floor cuts, `h = √(1 − ρ²)`. The other operand is the box `x`, `y`
-3 to 3, `z` from `h + d` to 4.

| ρ | d | less, common, union |
|---|---|---|
| 0.6 | 0, ±0.3ε | answer, right |
| 0.03, 0.01 | 0 | answer, right |
| 0.03 | 0.3ε, ±0.8ε | `JoinDesync`, all three |
| 0.01 | ±0.3ε, ±0.8ε | `JoinDesync`, all three |
| 0.1 | ±0.3ε, ±0.8ε | an escalation, all three |

The same ball cut square across by the box from `x = -2`, whose wall has no such corner, answers less and
common at each of these.

## Where to look

By reading, not traced. The box's face cuts the wall in a circle that passes `d / ρ` from the vertex, ten to
eighty bands off here. `vertex_section::entered_faces` asks that of each curved face that the section enters at the
vertex, and a corner with an edge in the plane is taken to hold the section along that edge alone, and so is
not asked. In a corner over half a turn the section also leaves by its other ray, inside the wall. A corner so
wide would have to be asked, where the edge's own side says that the plane passes on.

## Done when

The vertex refuses by name where it is in the plane and not on the wall's section, as at a corner with no edge in
the plane, or the operations answer.
