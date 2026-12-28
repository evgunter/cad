---
id: an-extent-roundeds-wide-window-misjudge-charge-has-no-row
kind: issue
title: ConicPoly::extent_rounded's wide-window misjudge charge is pinned by no row
status: open
opened: 2026-12-14
priority: P3
cost: E
---


`geom::ConicPoly::extent_rounded` (`crates/geom/src/curves/conic/polynomial.rs`,
`extent_rounded`) charges a window of half a turn or more a short chain's
charge of the swing for a crest the window's own test
(`ArcWindow::at_crest`) may misread by a few ulps. The mutant that
drops it survives every row (PR 9150's mutant table): the charge is
second order, and r1 (delta 2 on `8aae2c2c7`) read wide windows at no more
than 0.23 of their bound. Owed: a row whose wide window holds a crest at
the window test's own rounding, so the charge is exercised, or the charge
re-derived from that test's error.
