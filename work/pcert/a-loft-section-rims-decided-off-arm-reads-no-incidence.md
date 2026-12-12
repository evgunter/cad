---
id: a-loft-section-rims-decided-off-arm-reads-no-incidence
kind: issue
title: A loft section rim's decided-off arm reads only the pick, so a rim circle off its wall ends in the degree-1 lever instead of its incidence read
status: open
opened: 2026-12-09
priority: P3
cost: M
refs: [a-loft-section-rims-in-band-pick-offers-a-tolerance]
---

Split off `a-loft-section-rims-in-band-pick-offers-a-tolerance` (its
"decided-off arm, too" section, PR 6498's review fix Y10) when that
row's in-band half landed on `pcert/loft-section-rim-lever`.

## What

`crates/sweep/src/loft.rs` `describe_section_rim` ends every reading of
`geom_brep::pick_arc_rim` other than a picked row as
`LoftError::SectionRim { section }`, whose lever is "loft at v-degree 2
or more". The pick is an upper bound: it does not say whether the rim
circle lies on the wall at all. So two different facts end alike:

- a rim on the wall that no row holds, where the lever fits;
- a rim circle that is not on its wall, where it does not, and where
  the carrier's incidence read (`geom_brep::read_edge_incidence`) is
  the ending, as `topo::pcurves` `nurbs_iso_derive`'s arc rim reads it
  before its general lane.

A kernel-built loft places its rim on the row, so only a section the
loft itself mis-placed reaches the second case: on that path it is a
kernel defect reported as an input lever.

## Fix direction

Read the rim's incidence on the wall first and end a definite miss as
that read (a new `LoftError` arm carrying the certify error, or the
defect ending), leaving `SectionRim` for a rim on the wall that no row
holds. `sweep/src/loft.rs` is CARVEREST's and LATHE's ground per
`scripts/work.py territory`; the row stays on PCERT, where E5 filed the
original.
