---
id: a-shallow-crests-growth-is-undecided
kind: issue
title: A blend at a rim within some 20 degrees of smooth between coaxial supports is not settled by the growth
status: open
opened: 2026-12-24
---


`geom_brep::growth` spends its work before it reaches the size asked for
where the supports meet at a shallow angle and one of them is a torus. The
fixture is a post of radius 2 with a round of 0.6 at its top, 10, 20 or 40
degrees off smooth (`crates/geom-brep/tests/growth.rs`,
`a_gentle_crest_is_judged_on_its_faces_and_not_beyond_its_edge`).

**Today** these answer `GrowthRefusal::Undecided`, and the rest of the
fixture is decided:

- every ball tried at 10 degrees (0.18, 0.36, 0.54), proved to about 0.16;
- a ball of 0.52 at 20 degrees, of a true limit 0.58, proved to 0.42;
- a flat of 1.16 at 40 degrees, whose foot is nearly across the round
  (diameter 1.2), proved to 0.8.

It is no false answer. The ball's cells are narrow there because each is a
box of positions, whose slopes are wide by the box over the sine of the
angle. The flat had the same fault, and carries the slopes and the edge's
way along to first order instead (`growth/flat.rs`, `Square`). The ball's
cells do not.

**What it leaves out.** Coaxial pairs have, or are to have, exact arms, so
no such part depends on this. Two cylinders crossing square, balls and
flats, are decided wherever their walls meet at 0.1 rad or more
(`crossing_cylinders_are_decided_down_to_a_shallow_angle`). Not measured:
cylinders whose axes cross at a small angle, holes off the shaft's axis,
and a torus that is not coaxial.

## Done when

The poses above are decided, or the poses that a part can have without an
exact arm are measured and none is left out.
