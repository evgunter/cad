---
id: the-boundary-pass-reads-a-sides-distance-from-a-cone-or-torus-many-times-too-far
kind: issue
title: The boundary pass reads a side's distance from a cone 2 times too far, and from a torus up to 14 times
status: open
opened: 2026-12-23
priority: P3
---


Found fixing the same reading for limb 3 (#10054, 2026-12-23).

## What happens

`read_section` (`crates/geom-brep/src/ssi/section.rs`) decides whether a
wall's side lies on its partner (`ssi_boundary_on_partner`) by
`Pieces::metres`. For a partner read by its form, that divides `|φ|` by a
bound taken over the whole side's control box in the partner's frame. A
quarter rim's box reaches the partner's axis, where the bound is weakest.

Measured on limb 3's use of the same arithmetic, on the quarter rims of
`crates/geom-brep/src/pair_section/spline_implicit/rim_rows.rs`: 2.000 times
the true distance on the cone, 13.98 on a torus of minor radius 0.1 m.

So a side 0.6 ε off a cone reads 1.2 ε and is not taken as on it. The bound
is an upper one, so no side past ε is taken as on the partner. By the code
such a side goes on to the root search, or is reported as in the band; what
a caller then answers has not been run.

## What would close it

Limb 3 now reads each of 64 pieces of the stretch over its own points
(`SectionReader::metres_over`). The same reading here, and a row with a side
0.3 to 0.9 ε off a cone and a torus. The boundary pass sees many more sides
than limb 3, so its time wants measuring.
