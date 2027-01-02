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

## Traced on a drum less a ball (SECTARMS, 2026-12-25)

The trace is of another pose with the same finding: the drum about `y` of
radius 0.8 from `y` = 0.2 to 0.7, less the ball of radius
0.806225774829855 about `(0, 0.1, 0)`, poled on `x` or aslant. It refuses
`NegativeVolume` too, and builds poled on `y` (0.209439510). It has not
been run on the post above.

- The ball crosses the drum's base in a circle that meets no edge of
  either body. The join leaves such a circle uncut, so the piece it
  should part off stays with the rest, and the body is wrong: its volume
  is read rightly.
- The boolean knows. The interior-loop guard finds the pair
  (`through_the_join`, `boolean/ops.rs`) and its refusal is held until
  after the finished body's gate (`interior_loops?` in
  `boolean_pipeline`), which refuses first. The order is deliberate, and
  no wrong body comes out in either.
- Raising the guard's answer before the gate, a one-line change, was
  tried and not kept. Every such pose then says
  `CurvedPairUnsupported { site: InteriorLoopGuard }`, and the poses that
  build still do.
- Behind the same guard the finish can also stop at `TornComponent`: the
  drum bored along its axis (radius 0.3) with the lens of the two balls
  of that radius about `y` = 0.6 and 0.8, in all three operations, poled
  on `x` or `z`.

- The same drum less the lens of the balls of that radius about `y` = 0.1
  and 0.3, poled on `x` or `z`, comes here too: it refused
  `SectionLoopUndecided` until the join could decide a chord along the
  drum's rim. `NegativeVolume` reads to a user as a kernel defect, where
  this is a limit.

**The cure** is to cut the circle in, as the pole on the axis already
does, and not the order of the two refusals.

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

## The cause, and a trial of the cure (BORDERS, 2026-12-29; not landed)

Nobody has this row. The trial below was stopped by the wind-down of that day, not by a fault that it met.

**Why the circle is not cut in.** With crossings elsewhere, the cap's circle is cut in by `closing_meridians`
(`crates/topo/src/boolean/ops/interior_cuts.rs`). It takes a meridian that no first-pass section on the ball's face runs
along. It reads the sections with planes and with balls, and gives up on any other partner. The rod's own wall crosses
the ball's face, so it gives up on every rod whose cap the ball comes through. With the pole on the rod's axis the
operation builds.

**PR 12306 changes none of these poses**: 54 results of rods and a post against a ball answer alike with and without it.

**The cure for a cylinder's wall.** Its section runs along a meridian only where the wall holds a great circle of the
ball. An arc of one that lies on the wall lies there whole, since the plane cuts the wall in a conic, so the cylinder is
of the ball's radius about an axis through its centre. So where the distance from the centre to the axis, plus the
difference of the radii, is decidedly positive, the wall is no hindrance. In the match over the partner's surface, before
`_ => return Ok(None)`, with `WallMeridian` a new variant of `InteriorCutRead`:

```rust
geom::Surface::Cylinder { frame: wall, radius: wall_radius } => {
    let line = wall.axis().normalize();
    let aside = (center - wall.origin()).cross(line).norm();
    let wider = (wall_radius.get() - radius.get()).abs();
    if sign(InteriorCutRead::WallMeridian, aside + wider)? != Sign::Positive {
        return Ok(None);
    }
    continue; // no plane to stand clear of
}
```

**Tried** on PR 12306's head, through Python, ε 1e-9: 98 rods, each with the ball's seam at two places, in six
results: 1,176. 341 that refused build, none is lost, every new body is valid, and the new volumes agree with a
quadrature to 1.1e-4, which is about what the quadrature is good to. 170 still refuse.

**Does it end the negative volume?** For a rod whose axis passes through the ball's centre, yes: a rod of radius 0.8, from
−0.8 to 0.8, square to the ball's poles, less the ball of radius 1 refused `NegativeVolume` and builds. The post of
radius 0.3 above was not run. Eleven rods beside the centre refused `NegativeVolume` and refuse `CutOutlineUndecided`
now. Six results with tapered rods still refuse `NegativeVolume`.

**What it does not cure**

- A rod whose axis passes beside the ball's centre: 51 results refuse with "a cut the Boolean made across a sphere face
  closes into a face with two boundaries, and nothing the Boolean reads says which of them is its outside"
  (`CutOutlineUndecided`), where they refused before too.
- A tapered rod: the cone's section is not read. The same argument should hold: a cone holds a great circle only about
  an axis through the centre, with the ball's radius there. Not tried.

**Not done**: a test, the suites, other ε, a wall within the band of the ball's radius.

## `TornComponent` on a tube is this cause (SECTARMS, 2026-12-30)

The tube about `y` of radii 0.3 and 0.8 from `y` = 0.2 to 0.7, and the ball of radius 0.806225774829855 about
(0, 0.6, 0), at ε 1e-9. The ball crosses the tube's base in the circle of radius 0.7. The tube less the ball and
their meet:

| the ball | the interior-loop guard | answer |
|---|---|---|
| poled on `x`, on `y` or aslant | finds nothing | builds |
| poled on `z`, its seam through (`r`, 0.6, 0) | holds the ball's face against the base | `TornComponent` |
| the same, turned a quarter about `z` | the same | `TornComponent` |
| the same, turned a quarter the other way: the seam crosses the circle | finds nothing | builds, at the volumes of `x` and `y` |

With the tube's base moved down to `y` = −0.5, out of the ball, each of these builds at one volume (aslant not run).
The torn shell is the whole tube: its base is still one face, and joins the wall's upper part to its lower one
through the bore. The ring on the ball winds as the join read it, checked against its points in the first torn pose.
