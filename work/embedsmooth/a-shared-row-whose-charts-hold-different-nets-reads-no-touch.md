---
id: a-shared-row-whose-charts-hold-different-nets-reads-no-touch
kind: issue
title: A shared row whose two spline charts hold different nets along it is read as a crease only, so a touch there refuses
status: open
opened: 2026-12-17
priority: P2
cost: M
---

Filed by the contact-reader lane (2026-12-17).

**The gap.** C2 lets two spline walls on a shared row cross or touch, and the contact reader proves either over the whole row by `det(B′, D₊, D₋)` (`net_cover` in `crates/geom-brep/src/contact.rs`) only where the two charts hold the same net along the row (same knots up to a shift, same row controls and weights; `Posed::same_row`). A row both charts hold with different nets (another degree, other knots, or the same curve parameterised otherwise) falls to the crease reading over the row's cover (`ssi::row_crossing`, called from the shared-row arm of `run_checks` in `crates/geom-brep/src/certify.rs`), which certifies a crossing and refuses everything else. So a touch along such a row refuses, and check 4's fold leaves such a tangency unread (`WedgeRung::Span`).

**What would close it.** Reading the two charts' derivatives across the row on a common refinement of their knot vectors after reparameterising one onto the other, which needs the row's two parameterisations shown to be one up to an affine map. No builder mints such a row as a shared row today: the loft holds one back (below).

**A builder that holds such rows back** (loft-shared-row lane, 2026-12-20). The loft states a strut or an interior section's rim as a shared row only where both walls' nets hold it value for value (`one_row` in `crates/sweep/src/loft.rs`), because elsewhere the crease reading leaves a smooth junction unread and the certificate escalates (`shared_row_crossing`, an invalid margin). Two kinds of junction are held back, each keeping its one wall's chart image:

- A strut whose two nets hold the column in different weights. `skin::pin_strips` shares a junction's points between the nets, not its weights, and a rational strip refined at another section's joint can end on a weight its neighbour's does not. `a_loft_joint_and_a_cut_inside_a_sub_arc_are_functions_of_the_bulge` (`crates/sweep/tests/a_loft_computes_its_walls_in_t.rs`) builds two such struts. Stated as shared rows, `net_cover`'s `Posed::same_row` refused them and the loft refused at the first. The rows are one curve in proportional homogeneous coordinates, which a reading up to a scale of the weights would reach.
- An interior section's arc rim at v-degree 1. Its images are `Pcurve::IsoArc` rows, and `net_cover` reads `IsoLine` images only. `a_degree_one_slab_is_the_skinned_wall_on_its_span` refused at its first arc rim when the rim was stated as a shared row.

Once the reader reaches either kind, the gate in `describe_section_rim` and the strut loop in `assemble` can drop.

**The boolean's guard reads such a row and the edge's certificate does not** (2026-12-24). The interior-loop guard's reading of two spline walls along a shared row (`row_cover` in `crates/geom-brep/src/ssi/four.rs`) takes a piece the crossing margin reads no sign of as read where the walls leave the row to opposite sides of a plane (`crates/geom-brep/src/ssi/apart.rs`), whatever nets hold it. `row_crossing` is that walk with no such reading (`|_| false`), so the one row is clear to the guard and unread to the certificate. The cost is a refusal and no wrong body: a union that passes the guard can then stop where the rim is described, on a smooth rim whose two walls hold different nets. The apart reading shows that the walls meet nowhere else beside the row. The certificate also needs the row's class, a touch along all of it, so it cannot take that reading as it stands.
