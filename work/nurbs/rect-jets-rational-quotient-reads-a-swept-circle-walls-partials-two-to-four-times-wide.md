---
id: rect-jets-rational-quotient-reads-a-swept-circle-walls-partials-two-to-four-times-wide
kind: issue
title: NurbsSurface::rect_jet's rational quotient encloses a swept circle wall's partials 1.8x (S_u) to 4x (S_v) wider than their sampled range, so the injectivity monotone arm fails adjacent cells of the tour spring until they are 22.5 degrees wide
status: open
opened: 2026-12-10
priority: P1
cost: H
---

## Finding

Filed by EMBEDWALK (`spring-pairs` lane, 2026-12-10) from the trace in
`work/embedwalk/the-projectbox-springs-coiled-wall-spends-the-pair-budget-against-itself.md`
(`## Traced`; probe runs 48525298702 and 48527814072, instrument branch
`embedwalk/spring-pairs-probe`).

The tour's projectbox spring is four quarter-walls of a swept circle
(rational NURBS). The embedding walk spends its pair budget on adjacent
cells within one wall failing `injective::monotone` over their hull:
47,439 splits against 3,022 certified. At a 45° hull 87% of the
failures read monotone off sampled partials (a 9×9 grid of point jets,
close to tight, not a bound); at 22.5° they certify. Against those
samples, `rect_jet`'s `S_u` enclosure is about 1.8× wide and its `S_v`
about 4× (medians). That is the residual slack CLEAR's closed P0
`rect-jet-forms-the-rational-derivative-in-the-absolute-frame` left
after recentring ("below 3.7×").

## Owed

An enclosure of a rational patch's partials over a cell tight enough
that a swept circle wall's 45° cells read monotone, or the measured
reason it cannot be. P1 because the spring's P1 row waits on it (a
blocker takes the band of what waits on it). Re-measure with the
instrument branch above.
