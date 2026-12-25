---
id: the-region-door-reads-the-rest-of-a-torus-as-its-hole
kind: issue
title: The chart-region door reads a torus face that is the rest round one loop as the patch inside that loop
status: open
opened: 2026-12-25
priority: P1
cost: M
refs: [a-pair-on-a-wall-with-no-seam-is-read-apart-by-the-polygon-of-an-open-loop, check-6-passes-an-analytic-curved-face-whose-side-it-does-not-read, 11058]
branch: scalar/chart-regions-are-ordered-by-the-faces-sense
---


Found 2026-12-25 by PR 11058's reviewer, who looked for it on request. Rows:
`c_`, `c2_`, `c4_`, `c5_` in `rest_of_a_torus` on `scalar/review-loop-that-winds`
@ `ac8d07bb286`. The report is `briefs/reports/review-loop-that-winds-c.md` on
`scalar/briefs`.

A torus is closed both ways, so a loop that winds neither channel bounds a patch
and the rest of the surface, and a face may be either. The door
(`crates/topo/src/chart_region.rs`) takes the loop's polygon as the face:
`ScaledFace::build` turns a clockwise outer polygon round, whatever it meant.

Measured with four-sided patches, the rest and its patch being the two faces of
one torus. In all 1200 pairs the rest gives the answer of its own hole:

| the rest against a patch that is | truth | read |
| --- | --- | --- |
| elsewhere on the torus | share | `Empty`, 178 of 178 |
| inside the hole | apart | `PositiveArea`, 200 of 202 |
| across the hole's edge | share | `Empty`, 41 of 220 |

**No finished body reaches it today.** `finish` refuses such a face as
`CurvedSenseInverted`, which is check 6 making the same mistake (120 of 120
random holes, 60 of 60 L-shaped ones), on a body that is sound. The Booleans
handed out no such face in 2426, and the STEP importer refuses one.

**So the order matters.** Check 6 stops refusing the torus face when the cover
census takes over (`check-6-passes-an-analytic-curved-face-whose-side-it-does-not-read`,
its first PR), and from then on this door is live. It is mended first.

The mend: with the face's sense, a loop that turns against it on a chart closed
both ways says that the face is the rest. The door refuses that by name, or
reads the area with the polygon as a hole.
