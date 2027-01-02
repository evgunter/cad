---
id: a-sphere-face-whose-boundary-stands-off-its-sphere-has-two-readings
kind: issue
title: A sphere face whose stored boundary stands within the band off its sphere reads one of two reals, by its size
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## The question

Which real does a sphere face read when its stored boundary stands off
its sphere, inside the band? A union that keeps one operand's rim writes
such a face, and so does any record whose circle rounds at a large
radius.

`props::curved::sphere_face` has two forms, picked by how far the
boundary reaches from the face's anchor (`SphereShape::near`):

- **Near** (a face small against its sphere): the region that the
  boundary's rays bound on the sphere, `S = R³·K − d·(A⃗·e)`, with `A⃗` the
  stored boundary's vector area.
- **Wide**: `S = R·Area − w·A⃗`, with `Area` as `solid_angle` answers. For
  a region of more than a steradian, or one where its two readings part
  by more than 2e-12 sr, that is Gauss–Bonnet's, which reads each circle's
  plane as `(C − c)·n̂/R` over the stored `R`. Otherwise it is the fan's,
  which is the rays' region.

On a boundary that lies on the sphere they are one real. With `Areaₛ`
and `A⃗ₛ` those of the boundary carried to the sphere along its rays, they
part by `R·(Areaₛ − Area) + R·e·(A⃗ − A⃗ₛ)`, whose first term is zero where
the wide form's area is the fan's.

## Measured

`scripts/oracles/sphere_face_mpmath.py`, 50 digits, a cap of height `h`
whose rim stands `δ = 3e-10` off, near less wide, in units of `δ·Area`:

| cap | first term and second | second alone |
|---|---|---|
| `h/R` 1e-6, rim `δ` farther along its rays | 1.0e6 | 2.0 |
| `h/R` 1e-6, rim's plane `δ` farther along its axis | 1.0e6 | 2.0 |
| `h/R` 0.0651 (the threshold is about 0.067), along its rays | 16.2 | 1.81 |
| the same, plane | 15.1 | 1.69 |
| `h/R` 0.2, along its rays | 5.4 | 1.44 |
| the same, plane | 4.4 | 1.15 |

So the first term is about `(R/h)·δ·Area` where Gauss–Bonnet answers, the
second at most `2δ·Area`. Where the first is there turns on `δ`: a cap of
`h/R` 0.04 on R 50 parts by 25.9 `δ·Area` at `δ = 3e-10`, and by 1.88 at
`δ = 1e-12` and at `1e-14`, where the fan answers. A face that grows
across the threshold therefore steps by about `15·δ·Area` where its two
readings of the solid angle part by more than 2e-12 sr, and by less than
`2δ·Area` where they do not. An enclosure that straddles it hulls both forms, so no
reading is unsound there. Both forms read their own real to rounding, at
`f64` and at `Interval`
(`geom-brep/tests/a_sphere_face_reads_no_datum_at_a_lever.rs`,
`a_face_off_its_sphere_reads_the_form_its_size_picks`).

**Its enclosure holds neither reading of the README's.** A cap of a unit sphere
whose plane is at 0.3 and whose rim is raised `5e-10` has its area at
`Interval` in [4.39822971188411, 4.39822971188413], and the sphere's inside the
rim's feet is 4.39822971216686. Nothing is charged for the strip, where a
spheroid's face charges it (`Stretch::slack`). Its rates miss too, in
the radius by 2.8e-10 and in the plane's distance by 1.9e-9: with no bound
charged there is none whose rate could be.

## What each side has

- **The rays' region** is `[geom-brep.face-anchored.plane]`'s reading on
  the record: the surface says where the face is, and the boundary where
  on it the face ends.
- **The region closed to the stored rim** is the one a solid's other
  faces meet. Two walls that share a rim `δ` off one of them then bound a
  closed solid, where the rays' region leaves a strip `δ` wide between
  them.

The first term belongs to neither: it comes of Gauss–Bonnet reading the
plane over `R`, where the fan in `solid_angle` reads it over the circle's
own reach `√(offset² + ρ²)`. Reading it so would leave the two forms
`2δ·Area` apart whichever way the question goes.

The cone has the same question, since its shape term also reads a
stored boundary against its record.

## Done when

`crates/geom-brep/README.md` says which region a face whose boundary
stands off its surface is, every curved kind reads that one, and the row
above holds a face to it on both sides of the threshold.

Found by PR 10193's review.
