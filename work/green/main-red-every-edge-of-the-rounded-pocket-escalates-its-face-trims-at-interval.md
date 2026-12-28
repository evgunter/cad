---
id: main-red-every-edge-of-the-rounded-pocket-escalates-its-face-trims-at-interval
kind: issue
title: main red: filleting every edge of the rounded pocket escalates its face trims at Interval, ahead of the embedding question
status: open
opened: 2026-12-28
priority: P2
cost: E
---

## Finding

`sweep::all band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`
fails on main at `8553ed12b5` (ε 1e-9, topo and sweep at opt 1, its libraries at
`Interval`). It is in the slow set, so no hosted gate asks it. The op refuses before
any embedding is asked, on the pocket on the grid:

    every edge fillets, got BlendRefusal { verb: Fillet, error: Escalated {
        site: Chain, decision: FaceTrims, source: Indeterminate { margin:
        Enclosure { lo: -0.10000000000001646, hi: 0.9174122298434175 },
        predicate: "sweep::BlendDecision::FaceTrims" } } }

The closed row `the-rounded-pocket-embedding-row-pins-an-edge-and-reads-a-vertex-on-main`
is of the same test and another refusal, the embedding question's at a vertex.

**Not traced**, and which merge moved it is not known: the margin's enclosure is a
metre wide, so it is a reading too wide and not a trim in the band.

## What a fix needs

The reading of the face's trims at that chain, and why its enclosure is so wide.
