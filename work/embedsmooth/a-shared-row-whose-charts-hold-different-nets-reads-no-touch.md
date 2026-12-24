---
id: a-shared-row-whose-charts-hold-different-nets-reads-no-touch
kind: issue
title: A shared row whose two spline charts hold different nets along it is read as a crease only, so a touch there refuses
status: closed
opened: 2026-12-17
priority: P3
cost: M
closed: 2026-12-23
pr: 10036
branch: boxfinish/a-wall-is-compared-with-its-edge
---

Filed by the contact-reader lane (2026-12-17).

**The gap.** C2 lets two spline walls on a shared row cross or touch, and the contact reader proves either over the whole row by `det(B′, D₊, D₋)` (`net_cover` in `crates/geom-brep/src/contact.rs`) only where the two charts hold the same net along the row (same knots up to a shift, same row controls and weights; `Posed::same_row`). A row both charts hold with different nets (another degree, other knots, or the same curve parameterised otherwise) falls to the crease reading over the row's cover (`ssi::row_crossing`, called from the shared-row arm of `run_checks` in `crates/geom-brep/src/certify.rs`), which certifies a crossing and refuses everything else. So a touch along such a row refuses, and check 4's fold leaves such a tangency unread (`WedgeRung::Span`).

**What would close it.** Reading the two charts' derivatives across the row on a common refinement of their knot vectors after reparameterising one onto the other, which needs the row's two parameterisations shown to be one up to an affine map. No builder mints such a row as a shared row today: the loft holds one back (below).

**A builder that holds such rows back** (loft-shared-row lane, 2026-12-20). The loft states a strut or an interior section's rim as a shared row only where both walls' nets hold it value for value (`one_row` in `crates/sweep/src/loft.rs`), because elsewhere the crease reading leaves a smooth junction unread and the certificate escalates (`shared_row_crossing`, an invalid margin). Two kinds of junction are held back, each keeping its one wall's chart image:

- A strut whose two nets hold the column in different weights. `skin::pin_strips` shares a junction's points between the nets, not its weights, and a rational strip refined at another section's joint can end on a weight its neighbour's does not. `a_loft_joint_and_a_cut_inside_a_sub_arc_are_functions_of_the_bulge` (`crates/sweep/tests/a_loft_computes_its_walls_in_t.rs`) builds two such struts. Stated as shared rows, `net_cover`'s `Posed::same_row` refused them and the loft refused at the first. The rows are one curve in proportional homogeneous coordinates, which a reading up to a scale of the weights would reach.
- An interior section's arc rim at v-degree 1. Its images are `Pcurve::IsoArc` rows, and `net_cover` reads `IsoLine` images only. `a_degree_one_slab_is_the_skinned_wall_on_its_span` refused at its first arc rim when the rim was stated as a shared row.

Once the reader reaches either kind, the gate in `describe_section_rim` and the strut loop in `assemble` can drop.

## Closed

A row is no longer read as one net of both charts. The reader takes each chart's derivative across its row at that chart's own certified image of the edge, with the edge's own tangent, and cuts at the breakpoints of the edge's curve and of both rows (`net_cover`). So two copies in other weights, on other knots or run the other way read as two that agree (`a_walls_copy_of_the_edge_is_not_the_other_walls`), and the loft states such a strut as the shared row it is, unless its copy is not certified on the edge (`a-spline-edges-copy-in-other-knots-or-weights-is-refused-by-its-image-certificate`: along a spline edge the certificate still asks for the edge's own knots and weights). That the reader is handed certified images holds by what its callers pass and not by the type: `SideImage::of_edge` takes any certificate, one of another edge included, and the at-rest check of the stored rows refuses such a body. An interior section's arc rim is still held on one wall: its images are arc rims, which is `a-shared-row-on-iso-arc-images-is-not-read-by-the-net-identity`'s.
