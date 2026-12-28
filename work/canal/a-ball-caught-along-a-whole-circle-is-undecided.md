---
id: a-ball-caught-along-a-whole-circle-is-undecided
kind: issue
title: A blend whose growth stops along a whole circle at once is not settled past that size
status: open
opened: 2026-12-24
---


`geom_brep::growth` refutes a growth by enclosing one isolated point where
the two supports' offsets become tangent, and a path from it to a centre
that the growth reached (`crates/geom-brep/src/growth/stop.rs`, `beside`
and `pinch`). On coaxial supports the offsets become tangent along a whole
circle at once. No point of it is isolated, so the Krawczyk step finds no
regular critical point.

**Today**: a torus of radii 10 and 3 standing 1 below its middle on a
plane, with a ball of 2.1 inside the tube at the outer rim (true limit 2),
is proved to just under 2 and then refuses `GrowthRefusal::Undecided`. The
blend battery words that as a limit of the reading
(`UngrownWhy::Undecided`). It is no false answer, and it costs the whole of
the work allowed. The case is held by
`crates/geom-brep/tests/growth.rs`,
`a_ball_caught_along_a_whole_circle_is_undecided_past_it`.

A flat round a cone's rim is left open too: at the 10 mm circle of a cone of
half angle 45 degrees on a plane, a setback of 1 m is told undecided, proved
to 13.5 mm, and takes about 12 s (optimised). The lantern's lip is such a rim
(`crates/sweep/tests/conic_sizes_are_decided.rs`,
`a_chamfer_past_half_the_float_range_is_judged_by_its_growth`).

A cap of a sphere on a plane is read, though its circle is as whole: there
the ball is caught on the sphere's axis, at one point.

**Wanted**: on a pair that one axis carries to itself, the reading in the
half plane through that axis, where the tangency is one point again. The
coaxial arms have it in closed form
(`crates/sweep/src/blend/arms.rs`), so what this costs is the pairs that no
arm covers.

## Done when

The case above stops at 2, with the reason that is true of it.
