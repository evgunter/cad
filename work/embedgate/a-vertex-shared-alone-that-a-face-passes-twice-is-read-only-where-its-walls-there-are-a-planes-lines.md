---
id: a-vertex-shared-alone-that-a-face-passes-twice-is-read-only-where-its-walls-there-are-a-planes-lines
kind: issue
title: A vertex shared alone that a face passes twice is read only where every wall there is a plane's line: with an arc, or on a cylinder, the pair refuses Departure
status: closed
closed: 2026-12-24
pr: 10411
branch: embedgate/visit-corners
opened: 2026-12-24
priority: P1
cost: M
---

## Finding

Measured on `embedgate/merge-main-3` `afca119b75`, `f64`. `present_plane`'s `sectors` (`crates/topo/src/injective.rs`) reads a vertex the face's loops pass more than once as one corner a visit, for line edges only. Where one of the walls there is an arc, or the face is a cylinder, all four walls go to `curved_walls` together. Its readers of a corner at a vertex shared alone take exactly two walls (`alone_pair`), so none reads the cell: the cylinder is `Structural`, the plane `Local`, at every depth.

**Tests:** both in `crates/sweep/tests/curved_notch_pinch.rs`.

| body | the face passed twice | its two visits | partner | shared |
|---|---|---|---|---|
| `the_curved_notch_less_a_corner_pinch_meshes`, pose (3, 1, 0) | cylinder `6v1` | circle and ellipse, 0.76 degrees; ellipse and ruling, 82 degrees | plane `10v3` | `11v1` |
| `a_curved_notch_at_a_corner_pinch_builds_bodies_...`, pose (0, 3, 2) | plane `1v3` (and `19v5` in the other order) | line and ellipse, 14.7 degrees; two lines, 4.9 degrees | plane `20v3` (`24v1`) | `37v1` (`15v1`) |
| the same test, pose (3, 1, 0), other ops | cylinder `6v1`, `20v5` | as in the first row | planes `10v3`, `2v3`, `2v1` | `11v1`, `1v1` |

**The bodies are valid.** At the vertex the faces' sectors stand 70 to 174 degrees apart, and for each pair of sectors some plane through the vertex leaves both at a sine of 0.56 or more (computed from the stored carriers). Away from it: the cylinder's face has `x >= 1`, and `2v3` and `2v1` reach `x = 1` at the vertex alone; `10v3` meets the cylinder's face only in `z = 1`, where the one has `y <= 1` and the other `y >= 1`; `1v3` and `20v3` meet only on one line, on opposite sides of the vertex.

**Two of the bodies touch themselves at the pinch**, each with two vertices on that point and the contact recorded (measured on main at `416f49cff6` with this PR). The pinch less the notch, `(3, 1, 0)`, touches between its two shells: each shell asked by itself is embedded. The union at `(0, 3, 2)` touches within its one shell, and its face `1v3` holds both vertices, `37v1` and `39v1`. So every pair of `1v3` with a face there is refused as a sliver, rightly, by whichever of its edges ends at the other vertex: no reading of the visits changes that. A plane face with an arc on a visit is pinned in `topo::injective`'s `visit_rows` instead.

## What reads it

One corner a visit, by the readers there are (`present_vertex_corner`, `present_curves_corner`), the other visits' walls admitted in reach. Tried as a switch before the PR (not reviewed, no must-refuse row run): both tests pass at the default eps and at 1e-6. At 1e-12 a second cause is behind it, `a-quadrants-frame-at-a-narrow-corner-rounds-wider-than-eps-at-1e-12-so-its-leg-never-starts-at-the-vertex`.

**Why it should be sound** (a sketch, to be argued at the code). Let `C` be the hull of the cell and the vertex `V`. Each visit's `R` holds `C`, and in `C` every wall lies in its own visit's quadrant. The quadrants are cones at `V` and `C` is star-shaped about it, so a point of `C` in no quadrant joins `V` by a segment that meets no wall. Near `V` that segment is off the face, so the point is too.

## What must still refuse

- a partner that reaches into either sector, or lies between the two visits and meets a wall;
- a visit left out, or one whose corner is reflex or undecided;
- a wall that leaves its own visit's quadrant within the cell;
- a wall in reach that is on no visit, and a second vertex in reach.

`embedcorner/a-chart-face-pinched-at-a-vertex-by-four-coordinate-line-edges-is-untraced` is the case of four coordinate lines, which no body here has.
