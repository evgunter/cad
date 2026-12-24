---
id: a-trim-whose-edge-has-no-locus-certificate-is-read-at-the-whole-band
kind: issue
title: A trim whose edge has no locus certificate is read at the whole band, though its carrier's distance from the face can be certified
status: closed
branch: embed/trim-error-without-locus
opened: 2026-12-23
closed: 2026-12-24
pr: 9992
priority: P1
cost: M
---


`EdgeErrors::of` (`crates/topo/src/cell_region.rs`) read an edge's error
only where the edge held a locus certificate, which check 6 keeps for an
`Intersection` of two analytic surfaces alone. Every other edge's stop was
read at the band's top, K·ε, so a foot inside a face but within the band
of such an edge is placed by nothing.

With the rest ask on
(`the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`)
valid bodies refuse for it. The measured one is a circle elbow tilted
0.3, whose strut's foot is inside the cap beside an edge the cap shares
with a spline wall (`embed/head-on-any-carrier` found it, and that unit's
half is needed too).

Brief: `briefs/unit-trim-error-without-locus.md` on `embed/w3-briefs`.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before
any draw): a mistake is a silent wrong verdict on a short argument.

## The mend

An edge with no locus certificate takes the reading PR 9890 built for a
moved one (`EdgeErrors::reads_within`: `geom_brep::edge_operand` at
`Interval` over the edge and the face as stored), which reads any carrier
against any analytic face, and gives an error where it is read within ε. Pcurve rows are not read: a plane face stores
none, and the elbow's edge is on one. Spline faces stay at the band:
`a-spline-faces-trim-gives-no-error-so-its-stops-are-read-at-the-whole-band`.

**The tilted elbow still refuses.** At tilt 0.3 its first refusal (cap
`1v1` against `3v1`) is gone, and it stops at cap `1v1` against `5v1`,
`HeadFloor` at 1.1e-8, waiting on `embed/head-on-any-carrier`.

## What PR 10052 answers

A torus face's region reads some edges by the plane they lie in, and where
an edge stands off its torus and that plane grazes it, the section read is
far from the edge
(`a-region-reads-an-edges-plane-for-its-trim-though-the-edge-stands-off-its-torus`).
Main hides it on a face with an edge of no certificate, whose stops at the
band put the whole face there; giving that edge its error shows it. Measured
at ε 1e-9 on a patch of the torus (3, 1) bounded by a spiric arc about the
inner equator, two parallels and a meridian, the face's tube radius moved by
±0.9ε under them: cells at three stations of the arc, 1.5ε to 60ε along the
parallel on both sides, for seven offsets of the arc's plane from 1.0 to
1.995, both faces of the arc. Of 1,512 cells, main places 428 right and
leaves 1,084 undecided; this mend alone places 192 on the wrong side, up to
11.9ε from the arc; this mend with PR 10052 (`ce464fdff0`) places 1,108
right and none wrong, and leaves 404 undecided, the farthest at 19.8ε, at
offset 1.995. With the face not moved, none is wrong on any of the three,
and 48 of 756 are undecided with the mend against 540 on main. `Interval`
gives the same counts on main and on the two together. The probe is
`embed/leg-over-edge-probe-merged`.
With the crest unit's square surface as well (PR 10152, `11d5c8bf71`), the
counts are the same at both scalars.

## What PR 10170 answers

A cone's parallel leg reads an edge across the leg's plane, which is not
square to the cone, so an edge off its cone is crossed away from its foot
(`a-cones-parallel-and-a-spheres-small-circle-read-an-edge-off-its-surface-without-its-stand`).
As on the torus, one edge with no certificate hides it on main by putting
the whole face at the band, and this mend takes that away. **So this mend
owes PR 10170 before it lands.**

Measured through `cell_region` at ε 1e-9, `f64`: a patch of a cone between
two oblique plane sections, which hold certificates, and two rulings, which
hold none, the face's cone moved 0.9ε along its normal under them. Cells
1.2ε to 10,000ε beside the sections at eight azimuths, right / undecided /
wrong; both senses of the move and the faces on both sides of the loop give
the same counts:

| half-angle | main with PR 10152 | and this mend | and PR 10170 (`8d0b8621bd`) |
|---|---|---|---|
| 45° | 416 / 156 / 0 | 572 / 0 / 0 | 572 / 0 / 0 |
| 70° | 416 / 160 / 0 | 550 / 0 / 26, to 2.0ε | 576 / 0 / 0 |
| 80° | 416 / 160 / 0 | 526 / 0 / 50, to 5.0ε | 576 / 0 / 0 |
| 85° | 416 / 160 / 0 | 496 / 0 / 80, to 8.0ε | 576 / 0 / 0 |
| 89° | 334 / 160 / 82, to 49.8ε | 400 / 0 / 176, to 49.8ε | 576 / 0 / 0 |

With the face not moved, none is wrong on any of the three.

With all three together no cell is wrong at 1e-6 or 1e-12 either, and each
is placed but 2 to 4 of 576 at 1e-12 with the face not moved. A sphere's
patch between two oblique small circles, 0.005 to 0.5 radian about the
pole, and two meridians with no certificate, asked the same way at the
three tolerances: every cell is right. That patch was not asked without
PR 10170.

The row is `cone_stand_rows::a_cell_beside_a_section_off_its_cone_is_placed_on_its_side`.
PR 10170 keeps a cone right twice, by asking the rulings first and by
reading a parallel leg square to the cone, and the row is red only where
both are undone.

**Cost**, at opt level 1, one reading per edge of a face at each lift of
it, and a face lifted at most twice in one ask (once as each side) on the
two bodies looked at face by face. The question is
`topo::clearance::embedded` over all of a body's faces.

- **The tour's 84 bodies** (`demos/tour`'s `embed_walk`, its `ci-tour`
  profile, ε 1e-9), main and this branch: the same verdict and receipt on
  each, 78 held. Readings 1,318 to 3,626, their time 0.25 to 0.53 s of 112
  to 126 s asked (the two walks ran beside builds, so only the readings'
  own time compares). No body gains a tenth of its time: the most is 5%, on
  the lily's lantern (0.7 ms of 14 ms), and the most in time is 0.18 s of
  31 s, on the teapot, whose dear readings are splines on a sphere.
- **A spline carrier is the dear one**, against any analytic face, by its
  spans: about 0.6 ms a span on a plane, 0.7 to 2.6 ms on the curved
  kinds (the review's cubic fits of 80 and 160 points, the test profile). Two bodies the
  boolean builds from the loft prism, whose walls are splines, asked twice
  on each tree:

  | body | its uncertified spline rims | readings | their time | the ask, main | the ask, here |
  |---|---|---|---|---|---|
  | a groove of radius 0.2 through both curved walls and the floor | on the groove's cylinder | 16 | 0.27 s | 46.3, 42.0 s | 46.7, 42.4 s |
  | a ball of radius 0.25 taken out of a flat wall and the floor | on the sphere | 1 | 0.09 to 0.11 s | 31.6, 30.4 s | 32.2, 29.7 s |

  Both are `Embedded` on both trees. A whole hole through a wall does not
  build yet (`GermSectionUnbuilt`).
- **A periodic edge's certificate** was asked for the span's clamped view,
  where the support holds the stored loop, so every periodic section was
  derived again at rest: 288 readings, 61 s of the 100 s of
  `cell_region_bodies::a_cell_off_a_face_a_spline_section_bounds_is_dropped`
  at opt level 1, which takes 45 s with the stored carrier asked for. The
  same row at opt level 0, the `ci` fast suite's, goes from 606 to 298 s.
- What still pays the dear reading: a moved body's section splines (about
  0.24 s each on a sphere or a torus), and a spline rim with no certificate.
