---
id: a-round-wall-turned-against-the-plane-it-meets-has-its-rim-measured-over-a-box
kind: issue
title: "Over a box a round wall turned by a typed angle against the plane it meets keeps no proof at its rims, so the shell's gate splits them to its budget, past 7 GB"
status: open
opened: 2026-12-28
priority: P1
cost: M
---


A unit block with two round notches, their rods turned about `y` and `x` by the
number π/2, shelled with a wall of 0.04 ± 1e-7: the cavity gate passes 7.5 GB in
18 minutes. A straight groove beside a cross hole, whose rod is turned likewise,
passes 9.7 GB. Run on `boxfinish/probe-table-roots-corner-gaps` at
`8457da782fc`, with its corner roots switched on (2026-12-28).

**The pairs.** Of the splits read before the run was stopped, 13,033 of 13,395
and 5,864 of 6,388 are at four rims where a turned round wall meets an end
plane, split by `CertificateArm::Departure` at every depth. No other pair of
faces has more than 113, and the straight groove's rims certify. In all of them
the wall is presented by a side on the rim, and the zero of that side is what
does not show: the case of the straight rod, which tier 3's proof settles
(`topo::Tier3Facts::on_surface`).

**Why these keep no proof.** The drill is turned and the block is not. The cosine
of the number π/2 is 6.1e-17 and not zero. So the drill's axis stands 6.1e-17 off
the plane's normal, the rim is a circle that leaves the plane by up to 1.3e-17 m,
and that is no identity: `geom_brep::image_is_on` answers `false`. Any typed
angle between a round wall and the plane it meets is alike. Turned by an exact
quarter the drill's rims are proved, and so are those of a round body turned
whole, by any angle, as its ends turn with it. All are pinned as they stand by
`sweep`'s `a_hole_whose_drill_a_typed_angle_turned_keeps_no_proof`.

**A lead, not tried.** What moves with the box still cancels: the distance is a
rounding at every member, and the gate reads it 4e-7 wide because it takes the
image and the plane as two enclosures. So bound the distance over the box and the
edge's span as one expression, in the body's own scalar, with the identity as its
case of nothing. Such a distance counts as itself against ε, as the measured one
does. PR 10438 keeps a bound of that kind for spline edges, read at `Interval`,
where it would be as wide as the box.
