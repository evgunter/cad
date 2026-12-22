---
id: a-press-fit-of-two-revolves-with-aligned-seams-is-never-quietable
kind: issue
title: a press fit of two revolved parts whose seams lie at one azimuth is never quietable: the seams' crossing is a touch no assertion covers
status: open
opened: 2026-12-22
priority: P2
cost: M
---


Found by COINCIDE's `the-at-rest-containment-check-has-no-sphere-lane`
(branch `coincide/at-rest-sphere-lane`), building a press fit whose
overlap a cone bounds.

The fixture: a tube revolved about `y` (bore 0.5, outer 1, `y` from 0
to 1) and a pin revolved about the same axis (radius 0.505, chamfered
to 0.45 between `y = 0.6` and `0.655`), each placed at the identity.
Every revolve puts its seam meridian at the same azimuth, so the bore's
seam line and the chamfer cone's seam line cross at `(0.5, 0.605, 0)`,
on the overlap's own boundary. The census records that as
`UnrecordedContact { contact: EdgeEdgeCross { side: None }, margin:
Some(..) }` (margin 1.5e-15), which `topo::census_contact_row` maps to
a row. `localize`'s `covered` (`crates/editor-core/src/checks/at_rest.rs`)
counts any contact with a row as a touch "no assertion speaks for", so
the finding carries no `quieting` pair, and `Gap(bore, pin wall) ≤ −δ`,
which holds, does not quiet it.

The same pin turned a quarter turn about its axis is quiet under that
gap (`intent_s5_c_quietable::a_press_fit_ending_in_a_chamfer_is_quietable`
pins the turned fixture). The parts are the same solids either way; only
where their seams lie differs. A seam is a chart's cut, not a feature,
so whether a fit can be quieted should not depend on it.

Open: which side reads it. The census could recognise a crossing of two
seam edges (or of a seam and a real edge) lying on carriers the overlap
is bounded by as part of that overlap's boundary, or `covered` could
accept a crossing whose point lies on the component's boundary and
whose two edges lie on faces bounding it.
