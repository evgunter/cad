---
id: an-edge-ending-where-its-sections-sheets-meet-refuses-at-import
kind: issue
title: import: an edge that ends where the two sheets of its cone x cone section meet refuses at every band, its own ball cutting there
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found while tracing what `importgate/curved-rings` (PR 10265) still refuses
among bodies its review built: of 24 pairs of crossing rods and cones the
kernel united or subtracted, exported and read back, two refuse, both cone ×
cone, at ε 1e-9.

- Edge `#293` of one, `#350` of the other: `StepImportError::BuildEscalated`
  on `geom_brep::RulingRead::BranchStraddle`, an enclosure of
  [-3.2e-4, 5.0e-4] m and one of [-4.7e-4, 4.8e-4] m. The reading is which
  side of the region's ball both meetings stand on over the cell of a branch
  point, where the two sheets of the section meet
  (`crates/geom-brep/src/pair_section/ruling.rs`).
- Both cones' axes are nearly in the plane `z = 0`, and both edges start in
  that plane, at (0.010267, -0.004004, 0) and (0.010940, -0.014106, 0) m. So
  the edge probably starts at the branch point itself, and the edge's own
  ball, whose boundary passes through its ends, cuts there: no width of cell
  settles the side. That was read off the numbers and not traced.
- The first pair: apex (0, 0.15, 0), axis +y, half-angle 0.06656816377582381,
  and apex (-0.09954042518150166, 0.009572018028600774,
  0.0009487000704684988), axis (-0.9954081875636349, 0.09572018028600773,
  0.0004326861376221835), half-angle 0.028334178058563624.

The kernel's own boolean builds the same section, in the bodies' region.

It is kin to
`an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-a-coarse-band`,
whose readings settle at a small band and these do not. A sweep domain that
stands off the edge's ends would answer both.

The refusal offers moving the surfaces so that they clearly cross. They do
cross clearly.

## Done when

Both bodies read back, or the refusal says that the edge's own end is where
the section is cut.
