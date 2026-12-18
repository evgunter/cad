---
id: one-faces-chart-apart-in-band-pair-that-does-not-cross-has-no-arm
kind: issue
title: A pair of one face's cells, apart in the chart and within the band in space, that does not cross has no arm: distance cannot clear it and monotone is asked only of touching cells
status: open
opened: 2026-12-15
priority: P3
cost: H
design: true
---


## Finding

From the design fork on
`a-loft-wall-pinched-to-a-few-hundred-eps-reads-crosses-against-itself-within-the-band`
(record on branch `analysis/design-fork/a-short-ruled-walls-own-chart`,
`record.md`, A-1.md and B-1.md). All three designers said not to build
it now.

Two cells of one face that do not meet in the chart, whose images come
within the band of each other because the face is short across between
them, not because it comes back to itself, have no arm that can certify
them. The distance arm only clears: their lower bound is at or below
zero at every depth. The monotone arm is asked only of cells that touch
(`rects_meet`). So a walk that once cuts such a face along its short
direction makes pairs it can never certify, and spends the budget on
them.

On the pinched loft wall the trap is avoided by the cut: keyed to the
chart's singular set, the touching split no longer halves the short
rulings, and the elbows read `Embedded` with no new arm. A cut made for
another reason (a corner cut, a lean toward one side) could still halve
a short direction and fall into it.

**The candidate.** Certify one face's chart-apart pair by
`injective::monotone` over the two cells' chart hull, where the hull
lies in the face: the map is injective on the hull, which holds both
cells. Measured: it moved nothing on the elbows, with the old cut
(48828308184) or with the collapse reading off (49690747681, receipts
identical to 49690726735).

**It would extend ratified text.** `docs/ERROR-DESIGN.md` E7 says (2)
"is the interval distance test, except between two faces that share an
edge: there distance only clears". A non-touching pair of one face read
by a local certificate of (1) is a second exception, so building this
goes to Ev as an `[ev]` PR first.

**Priority P3.** No fixture is known to need it. Building it waits on
one: a valid body that refuses `Budget(Pairs)` on one face's chart-apart
in-band pairs under the singular-set cut.

## What would close it

Such a fixture found, and the arm built through Ev; or the row closed on
a measurement that the gate's residue rows hold none.
