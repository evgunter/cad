---
id: a-shared-row-whose-charts-hold-different-nets-reads-no-touch
kind: issue
title: A shared row whose two spline charts hold different nets along it is read as a crease only, so a touch there refuses
status: open
opened: 2026-12-17
priority: P3
cost: M
---

Filed by the contact-reader lane (2026-12-17).

**The gap.** C2 lets two spline walls on a shared row cross or touch, and the contact reader proves either over the whole row by `det(B′, D₊, D₋)` (`net_cover` in `crates/geom-brep/src/contact.rs`) only where the two charts hold the same net along the row (same knots up to a shift, same row controls and weights; `Posed::same_row`). A row both charts hold with different nets (another degree, other knots, or the same curve parameterised otherwise) falls to the crease reading over the row's cover (`ssi::row_crossing`, called from the shared-row arm of `run_checks` in `crates/geom-brep/src/certify.rs`), which certifies a crossing and refuses everything else. So a touch along such a row refuses, and check 4's fold leaves such a tangency unread (`WedgeRung::Span`).

**What would close it.** Reading the two charts' derivatives across the row on a common refinement of their knot vectors after reparameterising one onto the other, which needs the row's two parameterisations shown to be one up to an affine map. No builder is known to mint such a row today.
