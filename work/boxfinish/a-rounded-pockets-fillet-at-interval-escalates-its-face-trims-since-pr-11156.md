---
id: a-rounded-pockets-fillet-at-interval-escalates-its-face-trims-since-pr-11156
kind: issue
title: A rounded pocket's fillet at Interval escalates its face trims over a metre-wide margin, since PR 11156
status: open
opened: 2026-12-31
priority: P2
cost: M
---


`sweep::all band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`
(`crates/sweep/tests/band_closed_mixed_chain.rs`, slow set) has been red at 1e-9
and the least ε since **BOXFINISH PR 11156** ("a join compares no two pairs whose
order moves nothing", merge `bd104e0bf97`). Bisected by GREEN over main's
first-parent merges from `6070ea05cac` (2026-12-26, passes) to `d4ab7154519`
(2026-12-30, fails), in release at 1e-9: the merge before it (`cf64cf49ea0`, a
render of PR 11362's merge) passes and the merge fails. Main `d4ab7154519` reads:

```
every edge of the rounded pocket on the grid, at Interval: every edge fillets, got
BlendRefusal { verb: Fillet, error: Escalated { site: Chain, decision: FaceTrims,
source: Indeterminate { margin: Enclosure { lo: -0.10000000000001646,
hi: 0.9174122298434175, .. } .. } } }
```

At `f64` both pockets pass before it. The low end of the margin is the blend's own
radius, 0.1, and the enclosure is a metre wide on a pocket of that size, so a box
that was not cut, not a pose near its band. The PR changes how the join that
closes a cut pairs its ends; it names no fillet. Two other rows that turned with
it are `work/boxfinish/two-rows-a-join-of-pairs-that-move-nothing-turned-red.md`.

The same red is also filed as BAND's
`main-red-every-edge-of-a-rounded-pocket-escalates-its-face-trims-at-interval`
(P1, open, not bisected there).

GREEN (lane C, round 18) pinned the row at 1e-9 and the least ε on that refusal.

## Done when

The first pocket at Interval fillets again, or the row asks the refusal with its
reason, and the pin comes off.
