---
id: a-chamfered-hex-nut-refuses-to-shell-at-the-axial-doors-corner
kind: issue
title: A chamfered hex nut refuses to shell: the axial door has no corner for a cone and two planes along the axis
status: closed
opened: 2026-12-24
priority: P0
cost: M
closed: 2026-12-29
---

Found by `shell/open-conic` (2026-12-24). Run, not only read.

`topo::shell` on the chamfered hex nut (`cone_join_lane::nut_operands`,
their intersection) at `t = 0.05` refuses: "a corner where 3 moved
surfaces meet has no offset point: a line profile and a plane parallel to
the axis meet here off the axis" (`crates/topo/src/offset_axial.rs`, the
message at line 2058). The corner is where two flats meet the chamfer
cone.

Every face of the nut is a plane normal or parallel to the axis or a cone
about it, so `shell.rs`'s `offset_door` hands it to the axial door. The
general door moves the same body in by the same `t` and builds the smaller
nut to its closed form
(`cone_join_lane::a_chamfered_hex_nut_moves_in_to_a_smaller_nut`).

## Fix

Give the axial door the corner: the two planes meet in a line parallel to
the axis, whose distance from the axis is one radius, and the wall's
profile at that radius is the height. Or send a body with such a corner
to the general door.

## Closed (2026-12-26, `shell/open-conic-offset`)

The first fix. The axial door already solved the corner two planes along
the axis share with a round wall, off the line the planes meet in
(`offset_axial::cap_pair_corner`), and asked it of a circle profile alone.
A cone's straight profile is solved the same way
(`cone_join_lane::a_chamfered_hex_nut_shells`).

**A nut turned against its blank's seam** (2026-12-29, from both reviews of
PR 12078) has one more corner, of the chamfer and one flat, where the seam
ends in the middle of that flat's hyperbola. The door refused it
(`TogetherAxialCorner`) at any turn from 0.001°, and with it nuts of 4, 5 and
8 sides, a countersunk hole cut by a flat that clears the bore, and a whole
cone cut once along its axis. The corner now keeps its azimuth, so the seam
stays a generator, and the moved flat says how far out it stands
(`offset_axial::flat_on_the_old_azimuth`;
`cone_join_lane::a_chamfered_nut_shells_however_it_is_turned`,
`cone_join_lane::a_countersunk_hole_cut_by_a_flat_shells`).
