---
id: a-round-edge-that-meets-an-elliptic-cylinder-has-no-roots
kind: issue
title: A circle's or an ellipse's edge that meets an elliptic cylinder's wall, or touches it, has no roots
status: parked
opened: 2026-12-25
priority: P2
cost: M
blocked_on: [an-elliptic-cylinder-has-no-section-with-a-curved-surface]
refs: [a-round-edge-has-no-lane-against-an-elliptic-cylinder]
---

Cut from `a-round-edge-has-no-lane-against-an-elliptic-cylinder` on
2026-12-25.

`geom_brep::curve_face::pose` answers a circle's or an ellipse's span against
an elliptic cylinder as clear of it, or refuses the stretch that is not
(`crates/geom-brep/src/curve_face/conic_elliptic.rs`,
`ROUND_SPAN_NOT_CLEAR_OF_AN_ELLIPTIC_WALL`). Its roots, a touch, and a span
that lies on the wall are not read. The Boolean's reading of a conic run along
the wall (`conic_or_line_on`, `crates/topo/src/boolean/slit.rs`) answers
`CarrierUnread` for the same want.

**No Boolean reaches this alone.** Two planes meet in a line, so a round edge
always bounds a curved face. Where the edge meets the elliptic face, so does
that face, and the operand gate refuses the pair of faces
(`boolean_arm_exists`, `crates/topo/src/boolean/reduce.rs`) before any edge is
asked. So the roots wait on the section of that pair.

**The form is walked where it is, and not on the round image.** Through the
stretch of the section (`geom_brep::RoundWall`) the wall is round and the
edge a conic of another shape, which the round wall's lane
(`Door::ConicQuadric`) would read. But every margin it decides is a length on
the image, longer than the wall's own by up to the ratio of the semi-axes, so
each would be mapped back before it is decided, and the image's principal axes
read a direction that a nearly round one has none of. The wall's form along
the conic is already a trigonometric polynomial of degree two in the conic's
own angle, with its rounding carried (`Form`, in the file above), and the
conic × torus lane walks one of degree four (`Door::ConicTorus`,
`crates/geom-brep/src/curve_face/circle_torus.rs`). The same walk reads this
one, and metres come from the form's slope at the root.

## Done when

Every root of a dense family of conics against the wall is found, against a
sampled oracle, at ratios of the semi-axes from 1 to 100, with the touches and
the spans that lie on the wall named as such; and a plate with a round hole
touching and across a leaned post is united with it and cut by it, against
closed forms.
