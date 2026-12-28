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
(`crates/sweep/tests/a_round_drill_crosses_a_leaned_post.rs`). So are
parallel axes, touching or not
(`two-elliptic-cylinders-on-parallel-axes-have-no-section`). One pose has a row
of its own, walls as wide as each other across axes that meet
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

**Away from any touch a cone still refuses now and then**, more on an elliptic wall
than on a round one. Random poses, half-angles 0.02 to 1.5 rad, ratios of the
semi-axes 1 to 40, apexes inside, on and up to 40 widths off the wall; the count is of
those that refuse with every margin over 1e4 ε (the branch's reviews, `lathe/review-d`,
probe `cones`):

| ε | seed | poses | elliptic wall | round twin |
|---|---|---|---|---|
| 1e-9 | 1 | 300 | 0 | 0 |
| 1e-9 | 9 | 1500 | 5 | 0 |
| 1.37e-12 | not stated | 300 | 12 or more | 5 or more |

Before the sweep read a ruling's discriminant off its distance from the axis as well
(`RuledCone::quadratic`) the first row was 14 and 3.

The five at seed 9 all leave undecided where a loop crosses the region's ball
(`RulingRead::CutStraddle`), its margin read a few 1e-8 either side of nothing, and in
one from −3e-7 to 1e-6. In all five a slender cone runs along the wall's axis, to
within 0.6°. Why such a loop's crossing is read so wide is not traced. Metres; `u` is
the way of the first semi-axis, and the ball is the region:

```text
pose 211
  wall o (0.09446763891669596, 0.9315716019674883, 0.2855214705234416)
       axis (0.5712591551954462, -0.698553078347983, -0.4309136506725467)
       u (0.7290709210999182, 0.6730186770668025, -0.12450482852390854)  semi-axes 0.0248546170437117, 0.994184681748468
  cone apex (-22.482197863386773, 28.62054458192557, 17.755478815270937)
       axis (0.5712591551954462, -0.698553078347983, -0.4309136506725467)  half-angle 0.02
  ball (0.29566219713052033, 0.8030418658413117, 0.44151140595407246)  radius 2.006318409343239
pose 394
  wall o (-0.3272118401304151, -0.4878848239887046, -0.39652859915858074)
       axis (-0.9369777735679513, -0.2670991522860391, -0.2252347546177638)
       u (0.2388278261222904, -0.9601600181560088, 0.14509999656910344)  semi-axes 0.2748250964050178, 0.8244752892150534
  cone apex (30.510812272117725, 8.545355168024544, 7.016435651086029)
       axis (-0.9378365432429321, -0.2721718454248126, -0.21537201470060996)  half-angle 0.02
  ball (-0.44865277281054866, -0.28323499055285617, -0.19929253352660325)  radius 3.752717380065582
pose 432
  wall o (0.5828623142198953, -0.3089271492087678, 0.0867785133536468)
       axis (0.029570151703053892, 0.4349939725208246, -0.8999476929237668)
       u (-0.48635319887563855, 0.7928390785273227, 0.3672421020299543)  semi-axes 0.4554551968055486, 0.011386379920138714
  cone apex (0.4048429227563943, -0.3448828804884381, 0.7735533709211613)
       axis (0.029570151703053892, 0.4349939725208246, -0.8999476929237668)  half-angle 0.1
  ball (0.4729326211068474, -0.15637896908148916, 0.041235126626173124)  radius 1.2071081111494646
pose 563
  wall o (0.0695304950102143, -0.7707509357120783, 0.09728579065375709)
       axis (-0.5525919750552287, 0.7695843697388746, -0.3199718846370423)
       u (-0.5391352714573638, -0.6228344928815507, -0.5669306426253359)  semi-axes 0.021249706123338964, 0.8499882449335585
  cone apex (-0.3585895878983, -0.8711686219869503, 0.5951290325793305)
       axis (-0.5525919750552287, 0.7695843697388746, -0.3199718846370423)  half-angle 0.02
  ball (-0.23238324090849727, -0.9179725111257299, 0.5785855987491889)  radius 2.5283736411449365
pose 804
  wall o (-0.06729382601916904, 0.038546573516901016, 0.11568001769538651)
       axis (-0.12285348255606023, 0.7864318723185062, -0.6053362140376672)
       u (-0.978285926618563, -0.19856005759206577, -0.05941842566994962)  semi-axes 0.6986951657829599, 0.08733689572286998
  cone apex (3.2295997667436995, -21.990512947096917, 16.996244918084326)
       axis (-0.12285348255606023, 0.7864318723185062, -0.6053362140376672)  half-angle 0.02
  ball (-0.1622605249457201, 0.07906314119823649, -0.1016191153955706)  radius 3.6191474064580293
```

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
