---
id: a-twisted-lofts-cap-moved-inward-a-few-eps-escalates-at-its-seams-iso-boundary
kind: issue
title: A twisted loft's cap moved inward by a few ε escalates at its seam edge's iso-boundary reading (pcurve_iso_boundary, pcurve_envelope)
status: open
opened: 2026-12-13
priority: P3
cost: M
---


Found by the SCALAR lane `scalar/the-door-takes-the-enclosure` (PR 9200), while fixing its review's finding 1. Measured 2026-12-13 on `origin/main` itself (old corner solver; neither PR 9147 nor 9200 in it), with the review's row `sweep` `encl_curved_loft_shell::review_a_twisted_lofts_cap_moves_inward_by_a_few_eps` applied.

`topo::replace_face_offset(twisted_loft(0.3), top_cap, d, Tol::witness())`, ε = 1e-9, refuses `Op { DescriptionUncertified { edge: Keyed(12v1), Escalated { check: StatedImage } } }` for small inward moves:

- d = −0.5ε: `pcurve_envelope` in the band's gap (margin 1.0857e-9);
- d = −1.5ε (and the row's −3ε, −5ε, −8ε stop at the first): `pcurve_iso_boundary` in the band's gap (margin −1.6285e-9).

The corner itself is right. Each seam's moved corner is the cap plane's root a few ε inside the seam carrier's end: t = 0.9999999985 at d = −1.5ε, whether by the old `boundary_section` + `bisect` solver or by the crossing door PR 9200 routes it through. The shortfall the iso-boundary reading takes, 1.6285e-9 m, is the chord from that root to the carrier's end. So the re-anchored seam edge's chart image (an iso line, `Pcurve::IsoLine`) is read against the boundary iso at the carrier's old end, a few ε from the edge's new end. That is a stated image whose iso boundary is held to the edge's end at the band, which an inward move of a few ε puts in the gap. PR 9200's review measured the row green at its base `4c9c76dfdd`, so something between that base and main moved it; not bisected.

The row lives on PR 9200's branch, pinned red against this item.
