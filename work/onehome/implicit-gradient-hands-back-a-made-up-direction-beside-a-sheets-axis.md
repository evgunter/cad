---
id: implicit-gradient-hands-back-a-made-up-direction-beside-a-sheets-axis
kind: issue
title: implicit_gradient hands back a made-up unit direction a rounding off a sheet's axis, and each caller keeps itself from reading it
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

Found in review of PR 10076 (2026-12-23), on a question of Ev's: is a
tangent plane that is not there ever trusted?

`geom_brep::implicit_gradient` (`crates/geom-brep/src/implicit.rs`), on a
torus form, is `((ρ − R)·(w/ρ) + axis·h)/r`. Exactly on the axis `w/ρ` is
`0/0`, and the answer is NaN. A rounding off it, `w/ρ` is a unit vector in
whichever direction the rounding fell. At a horn's cusp (`R = r`, `h = 0`)
the whole gradient is then a unit vector square to the axis, so a check that
its length is one passes it, though the sheet has no tangent plane there.
A lemon's or an apple's apex is the same with a tilt. A cone's gradient does
this at its apex too.

Every reader found keeps itself from the point: the doors in
`topo::face_normal` answer nothing on a sheet, the edge's wedge reads
interior stations, the point-in-face lane leaves a point in the band of the
axis unread, mesh marks its singular corners, and a blend refuses a cap and
a sheet before it reads a corner. None of that is in the function, so a new
caller gets the direction with no warning. A cone has
`topo::face_normal::cone_point`; a sheet has no such door.

## Who reads it, by a logged run (2026-12-23)

Every reading of a sheet's normal within 1e-9 of its axis was logged with a
backtrace, over topo, sweep, mesh, step-import, step-export and stl at the
default ε: the fast sets, and the slow rows with a sheet's or an apex's name
(two slow cone rows were stopped unfinished). At a horn's cusp the function
returned NaN on the axis, and `(-1, 0, 0)` or `(0, 1, 0)` at 1.2e-16 off it,
at `Interval` as a tight certified enclosure. The callers:

- **the edge's wedge**, tier 3's check 4: `FaceJet::normal`
  (`crates/geom-brep/src/dihedral.rs`), from `class_pass`
  (`crates/geom-brep/src/edge_wedge.rs`). It is reached where an apex lies
  inside an edge, at a station: `topo`'s
  `validate::door_roster::a_sheet_apex_inside_an_edge_is_not_a_vertex`. The
  class it reads there means nothing, and its lever does not help: a sheet's
  is its tube's radius everywhere, where a cone's goes to zero at the apex.
  Check 6 refuses that body, and check 4 rests on it;
- **mesh's own unit row**
  `validate::tests::a_fold_reads_at_each_corner_on_every_chart_under_either_sense`,
  which calls it as its control.

None in a body that builds. Not run: viewer, editor-core and pncad, and the
other two ε. Not gated, and safe only by what is asked before them: blend's
`outward` (`crates/sweep/src/blend/battery.rs`) at a corner.

## What would close it

One door that reads a sheet's or a cone's normal at a point and refuses
within the band of the apex, and the ungated function kept to callers that
state why their point is clear of it.
