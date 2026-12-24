---
id: a-shared-row-on-iso-arc-images-is-not-read-by-the-net-identity
kind: issue
title: A loft states an interior arc rim as a row of one wall, though the reader reads it as a row of both
status: open
opened: 2026-12-20
priority: P3
cost: M
---

Filed by the loft-shared-row lane (2026-12-20).

**What is left.** The contact reader reads an arc rim's row
(`Pcurve::IsoArc`) as it reads a line rim's (`net_cover` and
`plane_cover` in `crates/geom-brep/src/contact.rs`), and a shared row
whose two images are arc rims certifies
(`a_shared_row_between_tangent_walls_holding_one_net_certifies_as_a_touch`,
`crates/geom-brep/tests/a_shared_row_is_certified_per_wall.rs`). The loft
does not state one.

**Where it bites.** A loft at v-degree 1 through three sections or more
holds each interior section's arc rim as the last row of the slab wall
below and the first of the wall above. It is a row of both charts, but
the loft states it as its image on the wall below (`describe_section_rim`
in `crates/sweep/src/loft.rs`), so the edge certificate does not read the
walls' contact along it.

**Done when** `describe_section_rim` states an arc rim as a shared row, as
it states a line rim, and `a_degree_one_slab_is_the_skinned_wall_on_its_span`
(`crates/sweep/tests/a_loft_computes_its_walls_in_t.rs`), whose first arc
rim read `Unread` when it was last stated so, passes.
