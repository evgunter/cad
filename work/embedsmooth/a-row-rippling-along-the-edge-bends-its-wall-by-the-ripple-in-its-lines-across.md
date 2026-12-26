---
id: a-row-rippling-along-the-edge-bends-its-wall-by-the-ripple-in-its-lines-across
kind: issue
title: A copy of a row that ripples along the edge within ε twists its wall's lines across, and a tie read at second order takes the twist for a bend
status: open
opened: 2026-12-23
priority: P3
cost: M
---

An edge's class is read off the wall that holds the edge exactly: the stored wall's jet with the edge's own derivatives in place of its row's (`EdgeOnRow::held`, `crates/geom-brep/src/contact.rs`). That takes the ripple of a stray row out of `S_u` and `S_uu`. It stays in `S_uv`: where the row alone ripples by `δ` over a length `ℓ` and the wall is right again a span `h` in, the wall's direction across tilts by about `δ/h`, up and down along the edge, so `S_uv` is about `δ/(hℓ)`. Where the wall's lines across leave the edge at a slant, the bend square to the edge reads that twist (`2ab·M`, the cross term of the second fundamental form).

**Measured** in `a_row_rippling_along_the_edge_is_a_seam_to_every_station` (`crates/geom-brep/src/edge_wedge.rs`): a ripple of 0.4 ε every centimetre, `h` = 0.5 m, over a run of 0.1 m. Every station reads a seam. With the lines across square to the edge the whole edge is a seam too. With them at 45° the fold of the whole edge refuses in band on `tangent_second_order`, at 1.6 ε. (A row of degree 2 or more along the edge would also carry the ripple in `S_uu`, at about `δ/ℓ²`; that part is gone.)

**Who meets it.** A file whose rows were rounded coarsely, with knots close along the edge. A body this kernel builds holds its rows to rounding.

**What would close it.** Reading the bend along the wall's own line across, not square to the edge, or conceding what the lower orders carry as C7 does at an end.

