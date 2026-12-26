---
id: main-red-a-carried-rim-arc-off-its-wall-refuses-by-incidence-not-by-its-image
kind: issue
title: main red: a carried rim arc whose wall is moved off it refuses by its incidence, where the row expects the image's refusal
status: open
opened: 2026-12-26
priority: P2
cost: E
---

Found by the merge of main into PR 10460. Run on main itself at
`f6317dfb8d`, at the default ε: the same failure, word for word.

`geom-brep pair_section::spline_implicit::rest_rows::a_carried_rim_arc_certifies_at_rest_and_refuses_once_a_surface_stands_off_it`
(slow set) fails at
`crates/geom-brep/src/pair_section/spline_implicit/rest_rows.rs:197`,
`s = 0.01, the sphere, the wall a thousand ε off`. The row expects
`PlaneNurbsRefusal::WallImage(WallImageStop::OffWall { .. })`, and gets
`Incidence(IncidenceRefusal(Decided { .. }))`: the carrier's points are off
the spline chart, `9.99e-7` m past the band.

Both say that the arc is off its wall, and with the distance.
`d08c2c054ab` ("An edge that refuses is judged by both surfaces of its pair
and ends on the strongest thing shown") made `IncidenceRefusal` an answer
of the edge door, and I read it as the cause; I did not bisect.

## What it needs

The row reads the refusal that the door gives now, its distance still held
between the band's escalation and the move. If the image's refusal is the
stronger one there, the door's order is what changes.
