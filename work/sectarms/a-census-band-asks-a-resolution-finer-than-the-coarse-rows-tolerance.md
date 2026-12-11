---
id: a-census-band-asks-a-resolution-finer-than-the-coarse-rows-tolerance
kind: issue
title: A census volume band asks a resolution finer than the 1e-6 row's tolerance on a body with much trimmed wall
status: open
opened: 2026-12-10
---


The every-op census harness measures each built result at a resolution
of 1e-6 m and asserts the bracket is within `1e-6·max(|V|, 1)` of the
volume (`crates/sweep/tests/common/op_census.rs`, `measure`, `band`,
`RESOLUTION`). A resolution is a mean displacement of the boundary, so
the bracket it leaves grows with the area the quadrature lanes measure,
whatever the volume. A body with enough trimmed spline wall is not
bracketed to its band at 1e-6 m, and 1e-6 m is the finest resolution
the 1e-6 row measures at (`ResolutionFinerThanEps`).

No census body was such a body until the plane's carried arc was imaged
on a lofted wall (PR 7537). Main refuses each cell below by the image's
miss (`PlaneNurbs(Limb { limb: ImageMiss, .. })`); with the one image
function they build. The lofted cylinder joined to a slab through its
wall measures 6.7884435760 m³ against the closed form
`2π + 1 − 0.5·0.9894834285 = 6.7884435930` (1.7e-8 apart), its bracket
± 1.09e-5 against a band of 6.79e-6.

The assertion and the band are unchanged. The results that build and
are not bracketed to the band are listed in `UNMEASURED`, each with the
ε rows it stops at, and `result_volume` holds each to stopping there by
`test_utils::pinned_red::row`: the pin is red the day one is measured to
its band, or stops otherwise. At a pinned row such a result is not held
to its volume oracle or to the shared `V(O ∩ B)`; in
`spline_subtract_intersect_census` its point membership is still read.

What is open: those results' volumes are unread at the pinned rows.
Either the measure brackets a trimmed spline wall more tightly at a
given resolution, or the census holds such a body by another oracle, or
its band follows the resolution and the measured area. Widening the
band is a change to what the census holds every other cell to, and was
not made in the PR that met this.

Measured on PR 7537's head after its trim-cost fix and the merge of
main's in-place trim refinement (opt-level 2), pad against band; the
default row is ε 1e-9:

| result | ε rows | pad | band |
|---|---|---|---|
| lofted cylinder / slab through the wall / O∪B, B∪O, O∖B | 1e-6 | 1.09e-5 – 1.10e-5 | 5.79e-6 – 6.79e-6 |
| … (the same three) | 1e-9, 1e-12: measured | 2.68e-6 | 5.79e-6 – 6.79e-6 |
| … / O∩B, B∩O, B∖O | 1e-6 | 1.46e-6 – 1.64e-6 | 1e-6 |
| lofted cylinder × a brick across the wall / O∪B, O∖B | 1e-9, 1e-12 | 7.55e-6 | 6.22e-6 – 6.35e-6 |
| … / B∪O | all | 7.59e-6 – 7.65e-6 | 6.35e-6 |
| lofted cylinder × a cylinder rod across the wall / O∪B, B∪O, O∖B | 1e-9, 1e-6 | 7.36e-6 – 7.54e-6 | 6.25e-6 – 6.32e-6 |
| … (the same three) | 1e-12 | the mass-property door refuses: "a quadrature enclosure with a non-finite width or area", each after some twenty minutes | |
| lofted cylinder × a slab through every wall / O∪B, B∪O, O∖B | 1e-6 | 1.09e-5 – 1.10e-5 | 5.79e-6 – 7.29e-6 |
| … (the same three) | 1e-9: measured | 2.68e-6 | 5.79e-6 – 7.29e-6 |
| … / O∩B, B∩O, B∖O | 1e-6 | 1.46e-6 – 1.64e-6 | 1e-6 – 1.005e-6 |
| wavy loft × a slab through every wall / B∖O | 1e-6 | 2.24e-6 | 1e-6 |
| wavy loft × a slab through every wall / O∩B, B∩O | 1e-6 | stops at its floor short of the resolution | |

The refusal at 1e-12 is typed (`PropsError::QuadratureUnsupported`,
`crates/geom-brep/src/props/quad/run.rs:755`, `mean_boundary_displacement`):
some bracket on the rod's trimmed wall came back non-finite. Which one,
and why only at 1e-12, is not traced; the image at 1e-12 holds the most
knots, and each refusal costs some twenty minutes before it is reached.
