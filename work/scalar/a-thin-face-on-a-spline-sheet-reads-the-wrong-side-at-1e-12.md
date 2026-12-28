---
id: a-thin-face-on-a-spline-sheet-reads-the-wrong-side-at-1e-12
kind: issue
title: A thin face on a spline sheet reads the wrong side at 1.37e-12, for one seed
status: closed
closed: 2026-12-27
branch: scalar/a-thin-face-reads-its-right-side
pr: 11873
opened: 2026-12-27
priority: P0
cost: M
---

`topo`'s `spline_trim::side::side_rows::seeded_thin_faces_are_read`
(`crates/topo/src/spline_trim/side_rows.rs:1474`) reads a face that a point
stands clear in as `Negative`, where it is `Positive`. It is an answer, and
not a refusal:

```
CAD_TOLERANCE_EPS=1.37e-12 CAD_FUZZ_SEED=0xdf5001452cd8a927 CAD_FUZZ_EFFORT=1
case 10: left: Negative, right: Positive
```

Case 10 is a strip 1.5 ε wide with a wider bump along one side
(`thin_shape`, family 3), on the sheet whose metric varies fiftyfold.

It is rare. The same seed passes at ε = 1e-9, and the seeds 1 to 60 pass at
1e-9, 1e-11 and 1.37e-12 (56 cases each). It was red at `573f509ae3c`, and is
red alike with the unit that met it
(`work/newverbs/a-screw-wall-cut-square-keeps-its-screw.md`), which changes
nothing that a sheet which is not a screw's wall is read by. Where the reading
goes wrong was not looked for.

`work/scalar/the-search-for-a-spline-faces-point-is-not-proved-to-find-one.md`
is about a point that the search does not find, which refuses.

**Done when** the seed reads `Positive` or refuses, for a stated reason, and
the case is a row of its own.

## Found (2026-12-27)

**The row's face was wrong, and not the reader.** `side`'s docs rest the
winding on the image of an edge that stands within ε of the edge at every
parameter. A body's images are certified so: `PcurveCertificate::envelope`
bounds `|S(P(t)) − C(t)|` over the whole span, and the pcurve pass certifies
each again. The row's face is stated by hand (`side_rows::Bent::face`), and
its images were a fit: quadratic pieces, cut in two until they stood within
0.02ε of the edge **or were 512**. The cap was silent.

Read in rational arithmetic, off the face, the net and the point that the
row's own `f64` run gave:

| | |
|---|---|
| the polygon of case 10 | simple, area `+4.8e-13`: counterclockwise |
| three long edges' images, 512 pieces each | 13.6, 1.17 and 0.87 ε off their edges |
| the five short edges' images, 4 pieces each | under `1e-4` ε off |
| the point read at | 6.2 ε off the polygon, which winds round it 0 times |
| the chain of images | winds round that point −1 times |

So the images of the strip's two sides cross, and past the crossing the chain
turns the other way. The reader counted what it was given. The strip is
1.98 ε wide at its bump, so no point is clear in it and `NotFound` is right.

The cap left the longest image `1.9e-11` m off, whatever ε is: over ε at
1.37e-12, and a fiftieth of it at 1e-9.

**Mended**: `Bent::face` runs edge and image at an even rate in `u`. The image
is then a quadratic and no fit, and the builder asserts at each piece that it
stands under its edge. The case is `a_strip_that_only_a_crossed_image_reads_is_refused`.

The old faces were read wrong in other ways too. At 1.37e-12, of 896 of case
10's family on its sheet (seed 101), two with a clear point in them refused as
`NoOneRegion`; and of 1,120 of every family (seed 7), one was read whose widest
disc is under 1.05 ε, and now refuses.

**The premise itself** has a place that is bounded and not proved: an iso image
is drawn past its own end or short of it, by ε at the most
(`work/scalar/an-iso-images-meets-are-not-held-clear-of-the-point.md`).

## Closed (2026-12-27, PR 11873)

The seed refuses as `NotFound`, for the stated reason that no point is clear in
a strip that thin, and the case is a row of its own. The kernel gave no wrong
answer: the row's own face did not hold what the reader is promised.
