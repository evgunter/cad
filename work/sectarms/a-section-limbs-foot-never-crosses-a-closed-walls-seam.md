---
id: a-section-limbs-foot-never-crosses-a-closed-walls-seam
kind: issue
title: A section's on-locus limb takes its foot from the trace's side of a closed wall's seam alone, and can read a miss that isn't one
status: open
opened: 2026-12-24
priority: P3
---

Found by the reviewer of PR 10397 (2026-12-24), by reading. No section that
shows it was built.

`nurbs_limbs` (`crates/geom-brep/src/ssi/certify.rs`) reads the carrier's
samples and `carrier_on_surface` its break by
`NurbsSurface::project_from_seed`, started at the trace's own image brought
into the domain (`ChartEscape::seed`). The run is clamped to the knot
rectangle and never crosses a seam. Where the sample's own foot is just past
the seam from where the image stands, the run ends pressed against the side,
which reads as a foot, and its distance is then how far along the wall the
foot is past the side. Decided nonzero, that is a definite miss
(`RefusedResidual::Over`) of a carrier that is on the wall.

It takes an image that misses its carrier's foot by more than the band, on
the other side of the seam, so it refuses and builds nothing wrong. The
seeded run is there so that a wrong image shows itself, and
`NurbsSurface::project_across` keeps that: it starts where the image says and
crosses the seam alone. `a-foot-at-an-acute-crease-on-a-walls-seam-is-inconclusive`
is the same site at a crease.

## Done when

Both reads go through `project_across`, with a row whose image and carrier
stand on either side of a seam.
