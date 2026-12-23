---
id: a-shared-row-on-iso-arc-images-is-not-read-by-the-net-identity
kind: issue
title: A shared row whose images are arc rims is not read by the net identity, so a loft's interior arc rims stay on one wall
status: open
opened: 2026-12-20
priority: P3
cost: M
---

Filed by the loft-shared-row lane (2026-12-20).

**The gap.** The contact reader's net identity (`net_cover` in `crates/geom-brep/src/contact.rs`) reads a shared row only where both images are `Pcurve::IsoLine` rows (its `affine` guard). An arc rim's image is a `Pcurve::IsoArc` row, which moves along `u` through the row's rational-quadratic parameter, so the reader returns `None` for it. The shared row's certificate then falls to the crease reading (`ssi::row_crossing`, from the shared-row arm of `run_checks` in `crates/geom-brep/src/certify.rs`). That reading read `Unread` on the first arc rim of `a_degree_one_slab_is_the_skinned_wall_on_its_span` (`crates/sweep/tests/a_loft_computes_its_walls_in_t.rs`) when the rim was stated as a shared row, and the certificate escalated (`shared_row_crossing`, an invalid margin).

**Where it bites.** A loft at v-degree 1 through three sections or more holds each interior section's arc rim as the last row of the slab wall below and the first of the wall above. It is a row of both charts, but the loft states it as its image on the wall below (`describe_section_rim` in `crates/sweep/src/loft.rs`), so the edge certificate does not read the walls' contact along it.

**What would close it.** Reading the `det(B′, D₊, D₋)` identity along an arc row. Both nets hold the row in `u`, so only the edge's parameter map onto `u` changes. Then `describe_section_rim` can state an arc rim as a shared row as it states a line rim.
