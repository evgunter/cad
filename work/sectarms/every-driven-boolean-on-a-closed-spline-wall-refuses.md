---
id: every-driven-boolean-on-a-closed-spline-wall-refuses
kind: issue
title: Most driven booleans on a closed spline wall refuse typed: tilted planes at the join, balls and steep planes at the pads, a crossing cylinder at a chart loop
status: closed
opened: 2026-12-23
priority: P1
closed: 2026-12-30
---

Closed 2026-12-30: each pose builds, or has a row that says what stops it.

## What was driven

Closed spline walls of height 1, one net each, capped by planes and held as two
faces: a straight and a bulged rounded sixteen-gon (`straight_barrel()`,
`barrel(1.0, 0.0)`) and a rounded square. Each was cut into its two faces at
`u` 0 and 0.5, on the seam, and at 0.05 and 0.95, off it. No verb makes such a
wall on main; a face described by its surface does (`FaceSurface::New`), and a
STEP file.

On main with PR 12285, `subtract`, `intersect` and `union`, at ε 1e-9 and
1.37e-12: 1,080 operations with those of
`a-brick-edge-on-a-closed-spline-walls-seam-or-beside-it-refuses`, each under a
cap of 600 s, the slowest 95 s. 666 build and 246 refuse. The other 168 were not
posed: the round walls cut at 0.05 and 0.95 cannot be made at 1.37e-12
(`work/pcert/a-correct-stated-image-far-from-the-origin-reads-in-band-at-a-fine-band.md`).
All 666 hold the volume of an integral over chords made apart from the kernel.
656 mesh to 0.02, and the ten that do not are the last two lines of the second table.
Every moved body finishes; six on the bulged wall were not held to a volume after
the move, as the reading stopped short of 1e-6 there.

## Builds, on every wall that could be posed

A half space tilted 0.3 rad about x, y or an oblique axis, and 1.2 rad about y or
an oblique one; an upright one through the seam, 1e-3 off it and at x = 0.6; a
ball of radius 0.3 inside one face or wholly inside the solid; a rod of radius 0.2
into or through the faces clear of the seam; a rod of radius 0.3 parallel to the axis.

On the two round walls also: a level half space, a slab, a half space tilted
1.2 rad about x, a ball of radius 1.5, and a brick into a face, across the seam,
through the wall and at a cap's corner.

## Refuses, or does not mesh

| Pose | Answer | Row |
| --- | --- | --- |
| on the square: the level half space, the slab, every brick, the half space tilted 1.2 rad about x | `GermSectionUnbuilt`, "a branch 0e0 m long is too short" | `a-steep-planes-section-of-a-closed-spline-wall-lists-a-branch-of-no-length` |
| a ball of radius 0.3 or a rod of radius 0.2 across the seam, on each wall | `CurvedPairUnsupported { site: InteriorLoopGuard }` | `a-ball-or-rod-across-a-closed-walls-seam-stops-at-the-interior-loop-guard` |
| the ball of radius 1.5, on the square | `ResultInvalid`, `VolumeUncomputable`, `FaceRead::AreaSide` | `a-ball-whose-cut-meets-a-square-spline-wall-has-no-decided-side` |
| a ball centred on the square's flat side | `NoGeneralLane { chart: Sphere, gap: Pose }` | `a-ball-centred-on-a-flat-spline-wall-has-no-image-through-its-poles` |
| an upright half space 20 ε off a seam that parts the two faces | `SplineRegionRead::Carrier` in band | `two-parts-of-a-spline-wall-a-few-tolerances-apart-refuse` |
| an upright half space 1e-3 or 20 ε off the seam, the bulged wall | builds; the mesh refuses `CertificateExceeded` | `work/tesslane/a-trim-edge-close-beside-a-crease-leaves-it-no-mesh-point.md` |
| the one 20 ε off, the square parted at 0.05 and 0.95, ε 1.37e-12 | builds; the mesh refused `PinchWedge` | `work/tesslane/a-pocket-cornered-20-eps-off-a-walls-seam-does-not-mesh-at-the-least-eps.md` |

Single poses on the straight wall at ε 1e-6, each with its row:
`a-ball-or-rod-centred-on-a-spline-walls-parting-line-refuses-its-sector-side`
and `a-steep-planes-section-of-a-closed-spline-wall-loses-a-branch`.
