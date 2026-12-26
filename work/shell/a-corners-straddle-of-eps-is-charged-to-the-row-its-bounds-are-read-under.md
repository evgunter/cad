---
id: a-corners-straddle-of-eps-is-charged-to-the-row-its-bounds-are-read-under
kind: issue
title: a corner's straddle of eps is charged to the row that its bounds are read under
status: open
opened: 2026-12-24
priority: P3
cost: E
---


## The finding

`replace_face::within_eps_along` reads a gap at the two ends of its reach,
each under `ReplaceFaceRead::VertexAgreement`, and hands
`geom_core::k_stats::straddle` that same name where the two disagree. That door
asks for the site's own straddle row, "so it is charged to neither bound's
predicate". So a reader of the K statistics, or of a refusal's name, cannot
tell a margin in band from two decided bounds on either side of the band.

It changes no answer. The census has the shape wanted: `EdgesGap` for the
bounds, `EdgesGapStraddle` for the pair.

Found by PR 10731's review.
