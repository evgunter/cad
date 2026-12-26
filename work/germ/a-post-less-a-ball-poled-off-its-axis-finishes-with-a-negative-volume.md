---
id: a-post-less-a-ball-poled-off-its-axis-finishes-with-a-negative-volume
kind: issue
title: A post less a ball wider than it refuses NotFinished NegativeVolume where the ball's pole is off the post's axis, and builds where it is on it
status: open
opened: 2026-12-24
priority: P0
cost: M
---


Found by the review of PR 10060, beside its subject. Run on main at
57c4f8391c and on that PR's 471690098527: the same answers.

**The pose.** All at `Tol::witness()`, each operand passed through
`sweep::test_support::finished`:

- the post: `sweep::extrude` of a circle of radius 0.3 about the origin
  (two bulge-1 arcs from (0.3, 0) and (-0.3, 0)) on the xy sketch plane,
  1 deep, so z runs from 0 to 1;
- the ball: `sweep::test_support::ball_poled(0.55, (0, 0, 0.5), pole, tol)`;
- `topo::subtract(post, ball)`.

| the ball's pole | ε 1e-9, 1e-6 and 1e-12 |
|---|---|
| +z, -z (the post's axis) | builds |
| +x, (1, 1, 1)/√3 | refuses |

    ResultInvalid { findings: NotFinished { findings: [NegativeVolume { solid: SolidKey(1v1) }] } }

**What the answer is.** Two rings, one at each end of the post: the ball's
radius is 0.229 at z = 0 and at z = 1, inside the post's 0.3. Each ring has
one sphere face, a narrow zone between two circles about z. The operands and
the operation are ordinary, so the row is P0.

**Not traced.** The finish reports the sign of a volume, so either the body
is wrong, or it is right and its volume is read on the wrong side of a loop.
With the pole on the axis the zone's two circles wind round the chart; off it
neither does, and the zone is an outer loop with a hole. A place to start,
by reading only: `geom_brep::props::curved`'s `sphere_loop_side` and
`pole_side`, the side that the mass properties integrate over
(`work/boxes/which-side-or-pole-a-face-holds-has-several-readers.md`).

**Done when** all four poles build at three ε with the closed-form volume,
and the cause is named: if a wrong body was built, where.

## Read 2026-12-26 (nothing run)

Does the side reading the row names decide this face? Not its pole half. In
`crates/geom-brep/src/props/curved.rs`, `side_of_sphere_loops` (what
`sphere_loop_side` calls) reads the poles (`pole_free_side`, `pole_side`) only
for a face of ONE loop. A face of two or more loops takes the side whose
`claimed_area` is positive, "with no chart pole involved". The zone has two
loops in the row's account, so if it reaches the integral as one face with
two loops, `pole_side` is not asked for it at any pole.
`sphere_face` also refuses a holed face whose bit disagrees with that side
(`PropsError::SenseInverted`), before it integrates. So a wrong bit on such a
zone alone should show as that refusal, and not as a negative volume.
Next step: look at which loops and which shells the result holds with the
pole off the axis, before the mass properties.

A second reading, of what the finding reports: `NegativeVolume` is not only
the volume's sign. `plus_v_errors` (`crates/topo/src/validate.rs`) raises it in
two places: where the walked volume is certified negative
(`PlusVVerdict::Refuse`), and, where it is not, where `side_at_infinity`
(`crates/topo/src/side_reader.rs`) reads `In`, which an aimed ray decides from a
face's sense before the volume is asked. Both write the same finding, so the
refusal in this row does not say which of the two spoke. The first thing to
print is the solid's `PlusVVerdict`: `Refuse` puts the fault in the loops or
their integral, `Pass` puts it in the senses or the ray's reading.
