---
id: an-elliptic-cylinder-has-no-section-with-a-curved-surface
kind: issue
title: An elliptic cylinder has no section with a curved surface
status: open
opened: 2026-12-24
priority: P1
cost: H
refs: [a-general-curve-on-an-elliptic-cylinder-has-no-lane, two-elliptic-cylinders-on-parallel-axes-have-no-section, an-elliptic-wall-of-its-partners-width-has-no-bisector]
---

Two cylinders whose axes cross, either of them elliptic, are built
(`CylinderCylinderPose`, `crates/geom-brep/src/pair_section/cylinders.rs`),
and a round drill through a leaned post holds its volume
(`crates/sweep/tests/a_round_drill_crosses_a_leaned_post.rs`). Two of their
poses have rows of their own: parallel axes that touch
(`two-elliptic-cylinders-on-parallel-axes-have-no-section`), and walls as wide
as each other across axes that meet
(`an-elliptic-wall-of-its-partners-width-has-no-bisector`).

**A sphere and a torus are marched** over the ball that holds them
(`EllipticMarchedPose`, `crates/geom-brep/src/pair_section/elliptic_marched.rs`),
and a ball, a ring and a cone's frustum across a leaned post's wall and a leaned
bore's combine in all four ways, each against a quadrature
(`crates/sweep/tests/a_ball_and_a_ring_cross_a_leaned_post.rs`). *Not yet*: a
touch of the two has no name, where a round wall's is read ahead of the march.
The wall's rulings against a sphere are a quadratic whose discriminant is a
trigonometric polynomial of degree two in the wall's angle, where a round wall's
is of degree one, so its double roots are the touches.

**A cone is swept by its rulings** (`ConeRuledPose`,
`crates/geom-brep/src/pair_section/cones.rs`), each read on the round image that
the wall shrinks to; its apex on the wall, a graze from outside and a crossing
from inside are named
(`crates/geom-brep/tests/an_elliptic_cylinder_meets_a_cone.rs`).

**How near a touch each refuses**, at ε 1e-9, on a wall of semi-axes 0.5 and 0.3
beside the round wall of the same half-width there: the gaps either side of the
touch, in metres, up to which the pair has no answer, of those tried: each decade
from 1e-9 to 1e-2, with 3 of each from 1e-6 up for the ball and the ring, and 2, 3,
5 and 7 of 1e-8 for the cone.

| partner | elliptic, let in | elliptic, clear | round, let in | round, clear |
|---|---|---|---|---|
| ball of 0.1, flat side or sharp end | to 1e-5 | to 1e-5 | to 1e-8 | to 1e-8 |
| ball of 0.1, inside | to 3e-6 | to 1e-5 | to 1e-8 | to 1e-9 |
| ring of 0.4 and 0.2, tube on the sharp end | to 3e-4 | to 3e-5 | to 3e-4 | to 1e-8 |
| cone of 0.08 rad, grazing from outside | to 3e-8 | to 2e-8 | to 1e-8 | to 1e-8 |
| cone of 0.08 rad, crossing from inside | to 2e-8 | to 3e-8 | to 1e-8 | to 1e-8 |

The march's accounting spends the budget (`SSI_MAX_CELLS`, 200 000), and not its
seeding, which reads 7000 cells at the most. It has to part the two
surfaces, or show each cell in a found tube, all over the patch where they run
side by side, in cells about as wide as the gap: about `1/gap` of them, for the
ball 2700 at 1e-3, 30 000 at 1e-4 and 100 000 at 3e-5. A ring let into a round
wall is marched so too, and refuses as widely; the pairs that answer nearer are
the ones whose pose is decided ahead. The cone's sweep runs out of its own cells
(`ruling_cells`).

**Away from any touch a cone refuses neither wall.** Of 300 random poses at
ε 1e-9, ratios of the semi-axes up to 40 to 1, none whose every margin is over
1e4 ε refuses, on the elliptic wall or on its round twin. Before the sweep read a
ruling's discriminant off its distance from the axis (`RuledCone::quadratic`) 14
did, and one pose of a slender cone 40 m off took 250 s of the 260 that the 300
took; they take 4 now, and the round twins 1.4.

**What is left is a spline.** `geom_brep::intersect::route`
(`crates/geom-brep/src/intersect.rs`) and `pair_section`'s `arm`
(`crates/geom-brep/src/pair_section.rs`) refuse it as not built. The wall's
enclosures, its one-point Hessian and its path series are there for the march
(`crates/geom-brep/src/ssi/enclose.rs`, `jet.rs`).

**An extruded body states such a pair** (`lathe/oblique-arcs`): two arcs
that meet, leaned, meet along a ruling of both walls. The body builds,
measures and meshes, since its strut is held in the walls' own charts, and
exports; STEP import builds an edge from its two faces' section, which is
their rulings, so a leaned leaf of two arcs comes back.

## Done when

A pair of two elliptic cylinders whose axes cross, and one of each with a
cylinder, a cone, a sphere, a torus and a spline, classifies and carries, or
a row of its own says why it does not; and a round hole drilled through a
leaned post holds its volume against a quadrature of its sections.
The shear that straightens the post makes the hole elliptic, so the round
lanes are no oracle here.

**A reader's fault that no Boolean shows.** `elliptic_wall::nearest` handing its
greater length for the lesser turns a row of its own red and no Boolean: near the
wall the two are one length to rounding, and it is near the wall that a Boolean
is decided by it. Its other half, a floor in `conic_elliptic` that is not in
metres, builds with a disc a few ε inside a slender post, which is undecided, and
is held by
`a_disc_a_hair_inside_a_post_is_told_by_how_far_in_it_is`
(`crates/sweep/tests/a_round_drill_crosses_a_leaned_post.rs`).
