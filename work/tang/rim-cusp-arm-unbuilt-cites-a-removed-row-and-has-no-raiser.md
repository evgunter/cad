---
id: rim-cusp-arm-unbuilt-cites-a-removed-row-and-has-no-raiser
kind: issue
title: BooleanError::RimCuspArmUnbuilt has no raiser and cites a removed contacthold row; tangent_locus's and NoCarrier::Tangent's docs describe retired states
status: open
opened: 2026-11-30
priority: P4
cost: E
---


Found by the circle-kiss designers (2026-11-30), off their question.

- `BooleanError::RimCuspArmUnbuilt`'s doc, and `route_rim`'s, cite `work/contacthold/a-touch-only-rim-with-no-derivable-locus-refuses-every-op-as-a-cusp.md`, closed and removed in 867b49a6cb. One designer reports that the variant has no raiser. If so, it is a dead variant: delete it and its registrations.
- `geom_brep::locus` (`tangent_locus`'s doc) says "No consumer builds the kiss edge from a locus of any shape", but the line cusp builds since `declared-cusps-second-order-wedge-arm`'s re-read.
- The `NoCarrier::Tangent` doc points readers to two locus doors for one fact.

If PR 7882 is approved, the circle-locus build changes these sites anyway. Fold this row into it.

2026-12-24: confirmed that nothing raises `RimCuspArmUnbuilt`; its own doc in `boolean/mod.rs` now says so, and still cites the removed contacthold row.
