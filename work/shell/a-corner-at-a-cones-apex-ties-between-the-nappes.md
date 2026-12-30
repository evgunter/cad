---
id: a-corner-at-a-cones-apex-ties-between-the-nappes
kind: issue
title: A plane moved off a cone's apex refuses at the apex corner, whose edge meets both nappes equally far off
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `shell/open-conic` (2026-12-24), once a wedge cap's hyperbola
planned. Run, not only read.

A quarter turn of a cone to its apex has two caps through the apex. Move
one in by `d`: its wall edge plans on the hyperbola's arc, and the offset
then refuses `two edges move one corner of the face to points 0.1 m
apart` (`crates/topo/src/replace_face.rs`, `solve_corners`), at
`d = 0.05`. The caps' shared line runs parallel to the axis at distance
`d` from it, so it meets the cone once below the apex and once on the
mirror nappe, `d/tan α` to each side of the corner's old place.
`offset_derive::analytic_root` seeds its Newton at that old place, the
apex, where the two roots are equally near and the cone has no normal,
and takes the mirror nappe's.

The refusal is typed and the body is untouched. Before, the same move
refused at the edge (`SectionVerdict::OpenConic`). A frustum's cap, whose
wall edge ends clear of the apex, builds.

`germ_cone_doors::a_cap_through_the_apex_moved_off_it_builds_on_the_hyperbola`
is that body, and it builds: the cone's axis runs into its wall (HONEONE's
one nappe, PR 12201), and the Newton, started in the plane through the apex,
takes the half that the axis runs into. That start is a tie: where rounding
puts it past the plane, as it may on a turned body, the Newton takes the other
half's root, and the offset refuses as above. HONEONE's distance to the half
(PR 12322) ends the tie.

## Fix

Root the line on the cone in closed form, which gives both crossings, and
take the one on the nappe the face's wall stands on. The wall's other
edges at the corner say which nappe that is.
