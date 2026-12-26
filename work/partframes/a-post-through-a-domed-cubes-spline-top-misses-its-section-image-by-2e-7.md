---
id: a-post-through-a-domed-cubes-spline-top-misses-its-section-image-by-2e-7
kind: issue
title: A box post through a biquadratic dome top refuses its minted plane × NURBS section edge at ImageMiss, 2e-7 off at ε 1e-9
status: open
opened: 2026-11-27
priority: P2
cost: M
---


## What

Found by the LATHE teapot lane while it looked for a small join fixture
(2026-11-27, `lathe/teapot-spout-section-loop`). Take the unit cube with
its top on the biquadratic dome
(`topo::test_support_fixtures::domed_cube`: the centre
control point raised to `z = 1.4`, crown `z = 1.1`). Union it with the box
post `[0.4, 0.6] × [0.3, 0.7] × [0.5, 2]`
(`test_support_fixtures::prism_z`) through
`boolean::through_the_join`. At ε 1e-9 this refuses in the join:

`Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: PlaneNurbs(Limb { limb: ImageMiss, margin: Value(1.97e-7) }) })))`

Each wall of the post is a plane meeting the dome in a smooth arc, well
inside both faces. A minted section edge whose image misses by about
200 ε is either an imprecise image or a limb reading that is too loose.
Which one is not yet known.

## Repro

Add to `join::holding_rows`:
`super::super::through_the_join(BooleanOp::Union, &domed_cube().0, &post, Tol::witness())`
(cube first; the other order was not run).

## The other order, and other posts

PR 7824's reviewer R2 ran the post first and got the same 1.97e-7
margin. Every plane × dome post R2 tried misses at rest by 2e-7 to
1e-6. So this is general to a plane meeting this dome, not one pose.

## Where it may belong

The miss is a limb's `ImageMiss` on a plane × NURBS section edge.
pcert's limb work found such misses on a curved foot path before: a
degree-1 chart image's chord error
(`pcert/a-limb-two-refusal-of-an-exact-closed-form-reads-as-an-off-surface-carrier`,
closed, `edge_nurbs::PXN_IMAGE_DEGREE`). If the minted edge's image is
that coarse image, the row belongs on pcert's slate with that limb
work, not here. Which image the minted edge carries is the first thing
to read.

## A plane across the lofted cylinder's rational walls misses by 1.2e-4 (2026-11-29)

Found by `quad/rational-trimmed-arm` while building a closed body on a
rational wall. `sweep::test_support::lofted_cylinder(2.0, tol)` (the unit
circle over `z ∈ [0, 2]`, four rational quarter walls) less
`topo::test_support::brick_with_fresh_keys((-5, 5), (-5, 5), (c, c + 10))`
with `c = 1.2`, through `topo::subtract` at ε 1e-9, refuses in the join:

`Join(BooleanJoin(Euler(DescriptionUncertified { edge: Minted, error: PlaneNurbs(Limb { limb: ImageMiss, margin: Value(1.20e-4) }) })))`

The same brick turned about the line `(0, 0, c) + t·ŷ` by 0.05, 0.1, 0.2,
0.3 and 0.5 rad misses by 1.21e-4, 1.25e-4, 1.37e-4, 1.59e-4 and 2.35e-4.
The level plane cuts each wall in a circle at an interior `v`, so the
miss is not the tilt's: it is five hundred times the dome's and six
orders above ε, on a section any loft wall meets. A ball cutting the same
walls (`sweep/tests/a_lofted_cylinder_less_a_ball_holds_its_volume.rs`)
builds, so the plane × NURBS mint is the class, not the wall.

## Read 2026-12-26 (nothing run)

Which image does the edge carry now? The wall's foot path, from
`carrier_image::carrier_image` (`geom-brep`), which its module doc says the
trace's certificate, the pcurve mint and the at-rest certificate all call. It is
at least cubic (`IMAGE_DEGREE`), and it takes knots where it misses the path
until every reading is within `IMAGE_MISS` (1/16) of the band's zero, for up to
`IMAGE_ROUNDS` rounds. `edge_nurbs::PXN_IMAGE_DEGREE`, the coarse image this row
suspects, is no longer in `crates/`.
So 2e-7 at ε 1e-9 is likely an older image's, and the payload should be measured
again before anything is built. An `ImageMiss` that still comes is either the
image's own stop where no span can take a knot (`ImageRefusal::Miss`) or the
certificate's bound over the span, and running out reads `WallImageStop::Spent`.
Next step: rerun the two repros above.
