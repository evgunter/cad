---
id: a-trimmed-faces-round-cost-does-not-count-its-images-own-knots
kind: issue
title: A trimmed face's round cost does not count its image's own knots
status: closed
opened: 2026-12-10
priority: P0
closed: 2026-12-23
---


The trimmed quadrature lane cuts a `General` trim image into Bézier
blocks at the image's own knots and at the round's uniform cuts
(`crates/geom-brep/src/props/quad/trimmed.rs`, `bezier_blocks`), and
each block is one cell of the round. Until PR 7537 the round's stated
cost counted the uniform cuts only (`images * pieces`,
`IMAGE_INIT_PIECES << round`).

An image of many knots was then measured at a cost its meter did not
see. The carried arc's image on a lofted wall holds 2518 control points
at ε = 1e-12 (`carrier_image::IMAGE_KNOTS` allows 4096): round 0 of its
face is 2518 cells where the meter reads 8, a factor of 315, and the
rounds after it add few cells until the uniform cuts pass the knot
count, so they cost as much and narrow little. Each round 0 of that
face took about 25 s at opt-2, and a question's first round runs
whatever it costs (`RoundWindow`'s doc), so the budget
(`KERNEL_QUESTION_WORK`) does not bound it.

Seen on `sweep`'s
`a_partner_across_a_lofted_wall_is_joined_on_its_section_value::a_ball_across_two_close_arcs_of_a_lofted_wall_passes_the_carry_and_the_join`
at ε = 1e-12. Main stops at the chord's certificate in 22 s. With the
arc imaged (PR 7537) the run first ran out of memory in the extraction,
which held one insertion plan per inserted knot; with the extraction
inserting a knot at a time it built a body valid to tier 3 in about
650 s at opt-2, 24 first rounds of the two walls' faces.

**Done in PR 7537.** The round's cost reads each image's own knots
(`OuterRule::round_cost_of`: an image costs the round's blocks or its
knot spans, whichever is more), so a question's budget reads the work
of a round under such an image. An image of no more knots than the
round's blocks costs what it did. Before this a walk to a resolution
that one face could not meet ran until a budget that read a sixtieth of
its work stopped it: the census cell `lofted cylinder × a cylinder rod
across the wall / O∪B` measured for over an hour at ε = 1e-12 before
its refusal. That refusal was the face's area enclosure, refused from
its first reading at a near-vertical chord of the trim whose affine
reading rounded below the chart (`chord_polygon_area`); PR 7537 reads
the chord inside its own ends, and the cell measures.

**What still stands in for the rest.** A face's first round is admitted
whatever it costs, so the lane refuses, typed, a face under an image of
more than 1024 knot spans (`TRIM_IMAGE_SPANS`,
`PropsError::QuadratureUnsupported`): such a body stops at its result's
volume rather than being measured in first rounds no budget admits.
That is a limit on bodies the kernel can build and validate, and it
goes when a first round is admitted against a budget.

`work/quad/the-trimmed-lanes-image-pieces-are-laid-per-image-not-per-span.md`
owes the same pricing from the other side (the round's pieces laid and
priced per span of the image).

Open:

- whether a face's first round is admitted against a budget at all;
  with that, `TRIM_IMAGE_SPANS` goes;
- each question re-derives the face's setup and its first round; one
  boolean asked the two faces 12 times each;
- a resolution's walk refines every face to exhaustion where one face's
  enclosure has no width to meter (`topo::props::resolution_stop` reads
  that face only once the walk is exhausted).

## A second holder of one plan per inserted knot

`topo::spline_trim::refined` (`crates/topo/src/spline_trim.rs`) refined
a homogeneous row through `refine_plan`, which returns every insertion's
plan at once, each as long as the row: memory quadratic in the knots
added. Containment reaches it for a face under such an image
(`solid_contain`'s `face_geo`, from validate's `plus_v_by_sign`). With
the lane's refusal above in place the lofted ball at ε = 1e-12 passed
its row in about 260 s at opt-2 with a peak resident size of 3.7 GB,
this site the largest holder; main stops in 22 s. Main has since
refined point knots in place (`plan_inputs::refine_in_place`), an
insertion costing the degree and not the row, and PR 7537 takes that
in its merge of main.

**2026-12-21, banded P0.** The tour's lily wall 8 (the lofted leaf
grown out of the stem's torus) builds at ε = 1e-12 on PR 7537 and stops
at its result's volume on this limit: a leaf wall's face lies under a
trim image past `TRIM_IMAGE_SPANS`. The join is one of
`work/splice/curved-demo-joins-build.md`'s stops, a P0 row, and a
blocker takes the band of what waits on it.

## The teapot at ε 1e-12 (2026-12-21, PR 9744)

With limb 3's tube cut (PR 9744), the trimmed lane's rounds are the
largest share of the teapot's recipe evaluation at ε 1e-12 on PR
7537's head: 64 `trimmed_patch_face_rounds` calls, 381 s of CPU across
the rayon pool of a 409 s evaluation (`ci-tour`, local), reached from
validate's volume sign (`plus_v_by_sign → at_round_zero`). The samples
stand in `composite_piece` and `column_integrals`, evaluating the wall
by de Boor at each piece. This is the open "each question re-derives
the face's setup and its first round", seen on a tour scene.

## Lily wall 8 at ε 1e-12: the span limit is the last stop (2026-12-22, `sectarms/demo-joins-remeasure`)

Measured on main `cef6ddf28e` (`ci-tour` profile, one 4-core box shared
with another build). The union is built and refused at its result's volume
on this limit, face 3v3, after 167 s. It is the joins' umbrella's only stop
at 1e-12 that is not the cone arm's
(`work/splice/curved-demo-joins-build.md`).

A probe that did not ship raised `TRIM_IMAGE_SPANS` past every image and
ran the same join:

- the trim images of 200 interior knots or more hold 697, 1183, 1443 and
  2119 of them (cubic);
- the union builds and passes its result gate after 160 s, no later than
  the refusal comes today;
- its volume at the tour's question is 0.05792376003 ± 1.74e-6 m³, against
  0.05792376018 ± 1.74e-6 m³ at ε 1e-9, about 165 s further on.

So nothing stands behind the limit for this wall, and the limit saves it no
time. Its reason is the bound it gives a first round no budget admits
(`TRIM_IMAGE_SPANS`'s doc). On these images that round is small beside the
question's: 5442 spans together, at the (3, 2) rational piece's weight of
3170 (`trimmed.rs`'s rational table), are 1.7e7 units of
`KERNEL_QUESTION_WORK`'s 6.4e7, by arithmetic and not by a meter.

Two sweep rows stop on the limit at 1e-12 as well, and are pinned on its
words: `a_ball_across_two_close_arcs_of_a_lofted_wall_passes_the_carry_and_the_join`
and `a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form`. The
second has a closed form to hold the volume to once the limit goes.

## Ev's answer (2026-12-23, PR 9813)

Yes to both questions ("1. sure 2. sounds good!"): no budget refuses a
first reading, and the kernel's constant pays only for refining past it;
a measurement's cost never follows how finely a trim curve was fitted.
The rule is `[tolerance.measure]` in `docs/DESIGN.md`.

The build, after the trim-pad change of PR 9765 lands:

- `TRIM_IMAGE_SPANS` is deleted, and the first reading's work is not
  charged to the question's budget;
- an image is cut at the round's uniform cuts only, a cut close to a
  knot moved onto it, never at the image's own knots;
- a piece not certified one-way takes the sliver factor ⌈R/2⌉, `R` the
  runs in which its control points move one way along the chord;
- a row measures a rational chart under a dense trim image, which the
  designers' prototypes did not;
- it closes this row,
  `work/quad/a-faces-round-zero-is-not-priced-before-it-runs.md` and
  `work/quad/the-trimmed-lanes-image-pieces-are-laid-per-image-not-per-span.md`.

## Closed (2026-12-23, `sectarms/first-reading-unbudgeted`)

Built as answered above. An image is cut at the round's uniform cuts
(`image_cuts`, `crates/geom-brep/src/props/quad/trimmed.rs`), a piece
may span any number of the image's knots, and its lune is charged at
`ImagePiece::lune_winding`. A round's cost is its cells, whatever knots
store the images. `TRIM_IMAGE_SPANS` and its refusal are gone, and a
question's constant pays only for refining past its reading
(`topo::props::Budget`). The rows that stopped on the limit build and
hold their volumes at ε 1e-12.

A dense image had also bought its face's area free, inside the first
reading. With that gone a thin plate off a lofted wall spent the constant
on its area and lost its sign, so a thin region's area is read off its
density, band by band (`AreaRule::by_density`), and no level of an area
costs past `AREA_LEVEL_WORK`; the row is
`a_thin_plate_off_a_lofted_wall_settles_its_questions`.

Left open, each its own row:

- `work/quad/each-question-re-derives-a-trimmed-faces-setup-and-first-round.md`;
- `work/quad/a-resolutions-walk-refines-every-face-before-it-reads-one-with-no-width.md`;
- `work/quad/a-met-resolution-can-rest-on-an-area-whose-lever-is-unmet.md`;
- `work/topo/a-thin-body-wound-against-its-faces-senses-can-pass-check-7-with-its-sign-undecided.md`.
