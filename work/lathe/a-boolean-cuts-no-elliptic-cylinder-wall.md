---
id: a-boolean-cuts-no-elliptic-cylinder-wall
kind: issue
title: A Boolean refuses to cut an elliptic cylinder's wall with a body of plane faces
status: open
opened: 2026-12-24
priority: P1
cost: H
refs: [a-split-cuts-no-elliptic-cylinder-wall]
---

A plane's section with an elliptic cylinder is a section value
(`crates/geom-brep/src/pair_section.rs`), and a straight edge meets the wall
by certified roots (`geom_brep::curve_face::route`), so an operand of plane
faces and straight edges needs no new curve lane. What refuses it is
`boolean_arm_exists` (`crates/topo/src/boolean/reduce.rs`), wherever the
other operand's box meets the elliptic face. A body clear of the wall unions
with it and measures right.

Behind the roster these arms read a round cylinder alone, and each is to be
decided as it opens:

- `boolean/join.rs`: a one-site loop on a closed conic, which is a plane's
  cut of this wall and so winds round it; and the walls it tests as
  `Cylinder` (`cylinder_read`, the island's retrace);
- `boolean/slit.rs`: `bend_across`, whose answer here is the section's own
  curvature and not the way to the axis; the carrier's pose; the disc side;
- `boolean/trace.rs`: how far the wall reaches off a plane, the section's
  support in place of the radius;
- the ring lane, where a cut leaves a loop in the wall that meets no seam: it
  runs on arcs of a circle, so on the wall's round image and not by swapping a
  radius (`a-split-cuts-no-elliptic-cylinder-wall`, Traps). The split did not
  need it and left it here. A split of a wall that already has a hole in it
  does: it refuses `RingIslandUnread` where the hole stays whole in one piece
  (`a_cut_beside_a_hole_in_an_oval_wall_refuses_as_not_read`, whose row then
  holds the cut to its volumes);
- `bool_planar_chord_spec` (`chord_join.rs`), the planar side's chord, which
  refuses the kind `SectionUnarmed`. Its section is `plane_wall_case`'s, which
  reads the kind now;
- `link.rs`'s `RuledChord`;
- `boolean/glue.rs`'s `ruled`, a tangency glued along a ruling, now that
  `tangent_locus` reads the pair;
- `link.rs`'s `Round` and the census's touch reading, which read a distance
  from the wall that is the root of a quartic: **a typed refusal first, and a
  row**.

`offset_axial.rs`'s `surface_residual` answers poison for the kind and stays
so: only the offset doors read it, and they refuse the kind first.

**The risk is a quiet arm.** PR 10460's two MAJORs were lists of kinds whose
`false` or `None` read as "nothing here". Its second review
(`review-delta.md` on `lathe/review-10460`, section 2) took one group of
sites on trust, "`None` that its caller refuses on", because this roster is
shut. So this unit owes that group one line per site in its PR body, beside a
line for each arm above.

**Ovals that touch along one ruling and cross along others.**
`tangent_locus`'s contract puts each carrier wholly on one side of the other,
and two ovals need not be: its arm returns the touch and drops the crossing
(D4 of the same review). Decided here, since this roster is what hides it.

**The oracle is the shear twin**
(`crates/sweep/src/test_support/shear.rs`: `Shear`, `twins`, and
`body_of_planes` for a box or a wedge): a shear along the sketch plane keeps volume and keeps planes plane,
and takes a post extruded along a leaning vector to the upright one. So a
leaned post cut by a plane or a box is the upright post cut by the sheared
one, which the round lanes build today.

The pieces that were cut from this row on 2026-12-24, in the order that the
LATHE orchestrator set: `a-split-cuts-no-elliptic-cylinder-wall`, this row,
`a-round-edge-has-no-lane-against-an-elliptic-cylinder`,
`a-general-curve-on-an-elliptic-cylinder-has-no-lane` and then
`an-elliptic-cylinder-has-no-section-with-a-curved-surface`,
`two-elliptic-cylinders-on-parallel-axes-have-no-section`, and
`two-elliptic-cylinder-faces-are-not-read-as-one-surface`.

## Done when

A box, a wedge and a leaning post of lines, each subtracted from, united with
and intersected with an elliptic post and a leaned obround across its wall,
match their closed forms: crossed whole, with a corner inside the wall, along
the axis, flush with a cap, and tangent to the wall. The round twin of each
keeps its answer to the bit, and the PR body gives a cut's cost beside its
round twin's, in counts of work.
