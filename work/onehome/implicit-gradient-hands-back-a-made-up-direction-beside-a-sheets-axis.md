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

## What would close it

One door that reads a sheet's or a cone's normal at a point and refuses
within the band of the apex, and the ungated function kept to callers that
state why their point is clear of it.
