---
id: a-projected-nets-parts-are-cut-at-piece-breaks-no-row-reads
kind: issue
title: a projected net's parts are still cut at the image's piece breaks, and at a halving depth of 20 no row reads the cut
status: open
opened: 2026-12-05
priority: P4
cost: E
---

Filed by the unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(PR 8033), on the orchestrator's ruling.

## What

`geom_brep`'s `pcurve_cache::speed::net_stretches` cuts each asked knot
span at the image's own piece breaks before it reads the parts
(`cuts.extend(breaks…)`). When a part's lever was a box and nothing was
halved, the cut was what answered a one-span rational quarter the mint had
cut in two. Now a wide part is halved to a depth of 20
(`part_stretches`), and the mutant that drops the cut survives: every row
of `speed_net_rows`, the three searches of `speed_net_search` at seed
0x5eed, and the fitted corpus of PR 8033 (58 section half-edges, bit for
bit) read the same without it. Before the halving it reddened the quarter
row, and at a depth of 6 the arcs search.

It was not removed in PR 8033: it is the reviewed design, the mint
certifies its sector condition on exactly those pieces, and every number
that PR measured was taken with the cut in.

## What a fix owes

Either the cut deleted, with the 300-seed surveys of
`the-projected-speed-bounds-spread-over-chart-turns-is-measured-not-proved`
re-run without it and the corpus re-read; or the row that reads it.

