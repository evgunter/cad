---
id: a-torus-face-off-its-surface-reads-each-loop-without-a-strip
kind: issue
title: A torus face whose loops stand off its torus reads each loop about a point of its own and no strip, so the choice of point moves the flux
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## What

`torus_loop` reads each loop about a point `q` of the torus beside one of its own stored points `p`, with `(q − p)·A⃗` read error-free. On loops on the torus the choice of `p` is the same number. On loops standing ±2e-10 off, flipping the pick moves the flux by 4e-10 of the area, and the two enclosures are disjoint (PR 10189's review).

**A box and its members can take different points.** The pick is
`first_by_coordinates`, off the record (ledger row F73), and a box that leaves
the order open keeps the loop's first point. So a leaf can enclose a volume
that a member's own reading is outside of, with nothing open. No certificate
wrong by it has been shown.

Under the ruling, the dependence on `p` is `(p₁ − p₂)·A⃗_strip`, which vanishes identically once the strip is read. Read the chart angles at the feet and add the strip.


## Ruling

Ev answered `[ev]` PR 10638 (2026-12-24) and approved `[geom-brep.face-anchored.strip]`: "this works! it seems like a clean solution, but if it ends up harder to compute than more ad-hoc definitions then it might not be worth the uniformity". A face is its surface out to the feet of its stored boundary (the surface's nearest points to it), joined to the boundary by a strip of segments from each foot. Its flux and vector area are that surface's, and its area is that of the part inside the feet. Every kind and every scalar reads this one real, and an enclosure holds it.

**Cost is part of the ruling.** Measure what the strip costs against today's reading. If it is clearly harder to compute, bring that back before landing it, since Ev weighed uniformity against cost.

## Done when

This kind reads the strip, at `f64` and `Interval`. Two properties are pinned: sliding a boundary point along the normal moves only the strip term, and inserting a vertex on an edge moves nothing. The face is held against an independent reference with its boundary off the surface by up to the band, and the *Not yet* beside `.strip` drops this row.
