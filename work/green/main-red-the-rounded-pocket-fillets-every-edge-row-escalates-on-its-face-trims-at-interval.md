---
id: main-red-the-rounded-pocket-fillets-every-edge-row-escalates-on-its-face-trims-at-interval
kind: issue
title: Main red (slow set): the rounded pocket filleted at every edge escalates on its face trims at Interval, before its embedding is asked
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Finding

`sweep::all band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`
(slow set) fails at ε 1e-9 on main at `8e8afd57a5` (2026-12-29), and alike with
PRs 12098 and 12193. It is on the grid, at `Interval`, and the fillet itself refuses
(`crates/sweep/tests/band_closed_mixed_chain.rs:433`), so no embedding is asked:

    BlendRefusal { verb: Fillet, error: Escalated { site: Chain, decision: FaceTrims,
      source: Indeterminate { margin: Enclosure { lo: -0.10000000000001646,
      hi: 0.9174122298434175 }, predicate: "sweep::BlendDecision::FaceTrims" } } }

It is not the failure of
`the-rounded-pocket-embedding-row-pins-an-edge-and-reads-a-vertex-on-main`, which is
closed. Which change on main brought it was not looked for.
