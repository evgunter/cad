---
id: a-cylinders-straight-corner-at-a-vertex-alone-splits-to-the-depth-floor
kind: issue
title: A cylinder's corner at a vertex the pair shares alone that is straight to the band reads Local at every size, so its walk splits to the depth floor instead of refusing
status: open
opened: 2026-12-24
priority: P3
cost: E
---

## Finding

Found in the review of `embedgate/cone-corner-alone` (PR 10243).
`vertex_corner_in` (`crates/topo/src/injective.rs`) gives a cylinder's corner
of a coordinate line and a curve at a vertex the pair shares alone a
quadrant whatever its angle. Where the curve leaves along the line's
continuation (180°), as a rim that runs on into a section ellipse at the
ellipse's vertex, every quadrant has a side along the line there, so none
holds the face, and `present_quadrant` answers `Local` in a cell of any
size. The angle is a fact of the vertex, so no smaller cell reads it: the
walk splits to the depth floor or runs out of pairs, where
`crates/topo/README.md` asks for a refusal at once wherever no smaller cell
could decide.

Measured by a probe on a unit row's fixture: `Local` at every cell size
tried. The cusp (0°) is `Structural`. No body is known to refuse by it.

A cone's and a torus's straight corner is given no quadrant by the same
function, off a lean (`chart_lean`) that is not decided at the corner's band.
The cylinder was left as main has it: that PR adds charts and changes none
that was read before.

## What is owed

Either the same refusal at once for the cylinder's line corner, or a run for
it: at a straight angle a line and a conic can be one run past the vertex,
as two conics are. The plane's line corner is to be asked the same question.

## Read 2026-12-26 (nothing run)

- The plane has the same gap in `vertex_corner_in`
  (`crates/topo/src/injective.rs`): it skips `line_leans` wherever
  `quadrant_chart` holds, which is a plane and a cylinder. Whether a plane's
  corner gets that far was not read through: `reading_in` offers it
  `plane_line` first.
- The fact is already read elsewhere: `visit_reads` calls `vertex_corner_in`
  and then `line_leans(..).is_some()` itself, on every chart, so a straight
  visit on a cylinder counts there as read at no depth.
- Dropping the `quadrant_chart` exemption makes `vertex_corner_in` answer
  `None`. In `curved_walls` that is not yet a refusal at once: with no other
  reading the corner goes on to `beside_curve`, and where that is `Local`
  to `beside_wall`. What those answer for this corner is the next thing to
  read.
