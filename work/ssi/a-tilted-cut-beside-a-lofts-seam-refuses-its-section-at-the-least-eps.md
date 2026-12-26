---
id: a-tilted-cut-beside-a-lofts-seam-refuses-its-section-at-the-least-eps
kind: issue
title: At the least ε a tilted plane a hair inside a round loft's waist refuses the split: its section's tube is not one arc, or its foot on the wall is in band
status: open
opened: 2026-12-25
priority: P3
cost: M
---


Found re-running PR 10853's gains on main at 506aa77356e.

## Measured

The loft of circles of radius 1.4, 1 and 1.4 at `z = 0, 1, 2`, straight
between them (`waisted` in
`crates/sweep/tests/a_cut_beside_a_lofts_seam_splits.rs`), split at
ε = 1.37e-12 by the plane through `(1 − k·ε, 0, 1)` with the normal
`(1, 0, 0.01)`:

| k | refusal |
|---|---|
| 12, 100, 300 | `Join(Euler(DescriptionUncertified { edge: Minted, error: PlaneNurbs(TubeNotOneArc { rungs: 1, cause: Short }) }))` |
| 30, 1000 | `Reduce(WallSection { why: Carry(Escalated(CarryMargin(…))) })`, on `SectionSiteRead::SiteFootAlong` at 1.7e-12 and 2.2e-12 |

At `k = 1e4` it splits, and so does the untilted plane, `(1, 0, 0)`, at
12, 100 and 1e4. At ε = 1e-9 and 1e-6 the tilted cut answers as it did
before that merge of main.

At 12 and 100 it split, with the right volumes, on PR 10853 before it
merged main (base 140f6db627d). The exits it matches are the same
before and after, and it refuses alike with that PR's earlier matching
on the merged tree, so the change is one of main's between the two.
Which one was not looked for.

The same `TubeNotOneArc` turns up at ε = 1e-9: PR 10960 reports it for
a bulged wall against a flat sheet leaning 5e-4, in both orders at one
height and in one at another, with the cause not traced. One cure may do
both.

## Done when

The five cuts split at ε = 1.37e-12 with their volumes, or the refusal
is shown to be the right answer there, and a row holds whichever it is.
