---
id: a-zero-charge-lever-reads-an-invalid-margin
kind: issue
title: A face whose least radius of curvature is zero (a spindle, a horn torus) charges a sector side 0/0, an Invalid margin, not a refusal
status: open
opened: 2026-12-07
priority: P2
cost: E
---


Found by the sweep in the klein wall 3 fix
(`main-red-klein-wall-3-escalates-an-invalid-pierce-margin`), which
fixed the spline instance of the same class: a charge lever that is not
a number.

`geom_brep::min_radius_of_curvature` (`crates/geom-brep/src/implicit.rs`)
answers ZERO for a spindle (`Surface::Spindle`, both sides) and for a
spindle or horn torus (`R ≤ r`, its outer side), and its doc says
"every charge read from it refuses". `PierceLever::of`
(`crates/topo/src/boolean/sectors.rs`) passes that zero through as
`Everywhere(0)`, and `bound_side::sagitta_charge` then reads
`l = min(slope·0/2, reach) = 0` and returns `slope·0 − 0²/0`, NaN. So
`bound_side::read` settles `bool_pierce_sector_side_curved` on a
non-number, and the boolean answers `Escalated { PierceCurvature,
MarginDiag(Invalid) }` rather than a refusal that names the bend. This
reaches both the pierce lane (`vtxfac`'s `pierced_lever`) and the
vertex-pair reader (`sectors::charged_read` through `charge_lever`).
`sectors::cut_ray` divides by the same lever (`arm/0 = ∞`), which
decides rather than poisons.

Not reproduced on a body: no fixture pierces a spindle or a horn torus
at a vertex. The charge's limit as the lever goes to zero is zero
(`slope²·lever/4`), so a zero lever is a charge decided `Zero`, a tie
the charge made, which `charge_tie` refuses as
`CurvedSectorSideUnsupported`, the refusal the doc promises.

## Done when

- A bound read against a face whose lever is zero refuses by name, with
  a row in `topo` pinning it, and `sagitta_charge` builds no margin from
  `0/0`.
