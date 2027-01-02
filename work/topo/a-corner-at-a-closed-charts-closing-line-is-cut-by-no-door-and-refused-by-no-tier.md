---
id: a-corner-at-a-closed-charts-closing-line-is-cut-by-no-door-and-refused-by-no-tier
kind: issue
title: A corner at a closed spline chart's closing line is cut by no door and refused by no tier
status: open
opened: 2026-12-28
priority: P2
cost: M
---

## Finding

A spline wall may close on itself and turn a corner where it closes. A STEP
import takes such a wall, and one boolean then leaves **one face lying across
the corner**, with no edge there. Tier 3 passes it.

DESIGN `[topology]`, "A cut on a face is there because its author wrote it or
because a reader needs it", has the kernel add a cut "where a reader would
otherwise meet a break inside a face: where a carrier is not C¹ by its knot
structure", and says that no join takes it out again. A corner at a closing
line is the same break, but no knot shows it: the two sides are the two ends
of the knot domain. So three places that keep the clause at a knot miss it:

- **import** splits a face at each interior C⁰ knot
  (`crates/step-import/src/knot_split.rs`), and not at the closing line;
- **the merge** joins two faces of one surface key and one sense by the key
  alone (`Continuation::one_key`, `crates/topo/src/merge_faces.rs:1314`, asked
  at `:3751`), and does not ask whether they meet smoothly;
- **tier 3** reads the interior knots (`surface_crease_errors`,
  `crates/topo/src/validate.rs:9652`, `ValidationError::CreasedSurface`).

The clause says "in two places only", a knot and a chart singularity, and does
not name this one.

## The body, by public doors alone

An extruded teardrop, written by hand as other systems write a closed wall:

- **The section** is a closed quadratic B-spline, 18 control points, knots
  `0, 1/16, …, 1`, clamped. Point 0 and point 17 are `(1, 0)`; point `k` for
  `k = 1 … 16` is `(cos a, sin a) / cos(π/16)`, `a = (2k − 1)π/16`, but point 1
  is `(0.4, 0.35)` and point 16 `(0.4, −0.35)`. It turns 117° at `(1, 0)`, so
  the angle inside is 60.5°, and it does not meet itself elsewhere.
- **The wall** is a `B_SPLINE_SURFACE_WITH_KNOTS` of degrees 2 and 1, those
  points at `z = 0` and `z = 1`.
- **The edges** are three: each rim one closed `EDGE_CURVE` on the section, both
  its ends the vertex at `(1, 0, z)`, and the seam a `LINE`.
- **The faces** are three: two planes, each bounded by its rim, and the wall,
  one `EDGE_LOOP` of the bottom rim, the seam up, the top rim back, the seam
  down.

`step_import::import_step` returns it finished: 3 faces, 3 edges. Then
`topo::subtract` takes away a brick that fills `x < 0.1`, or `x < −0.4`. The
result has 4 faces, one of them on the wall. How the seam's edge goes, by the
merge or by the join, was not traced.

The volumes are right: 2.867638 whole, 1.096853 and 2.074729 after the cuts.
The three areas worked out from the control points agree to 1e-8.

The merge alone does it too. The fixture `topo::test_support::barrel_solid` on a
wall with such a corner, cut into two faces *on* the closing line, comes out of
the same `subtract` with one wall face.

## What reads such a face

| reader | at 117° |
|---|---|
| tier 3 | passes |
| volume, and the mesh | read it, and agree to the mesh's chord error |
| the normal at a point on the line (`geom_brep::chart_normal_at`, `crates/geom-brep/src/dihedral_side.rs:597`) | refuses, typed (`NormalAtError::SplineCrease`); by reading, not run |
| offset and shell | not known: they refuse the smooth wall too, for the fit's sample cap |
| the embedding question (`topo::clearance::embedded`) | refuses, typed, with PR 10576; on main it says `Crosses`, which is wrong, of the smooth wall as well |

Up to 90° on this wall the embedding question answers `Embedded`. It needs
nothing from the answer here: at such a line it refuses at worst.

A loft or a sweep makes no such wall, by reading: its walls are one segment of a
profile each, a line or an arc, and neither closes on itself
(`SweptKind`, `crates/sweep/src/swept.rs`).

## What is open

A knot is read exactly, by its multiplicity. A corner at the closing line shows
only as an angle, and an angle is read on a band. So where does a turn begin to
need an edge? `chart_normal_at` gives a reading of it today. That is a question
for this program, and maybe for Ev.

## Done when

It is settled whether a face may lie across such a corner, and import, the merge
and tier 3 hold to it alike.
