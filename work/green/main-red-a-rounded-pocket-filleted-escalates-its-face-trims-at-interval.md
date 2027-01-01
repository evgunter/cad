---
id: main-red-a-rounded-pocket-filleted-escalates-its-face-trims-at-interval
kind: issue
title: Main red: every edge of a rounded pocket, filleted at Interval, escalates on FaceTrims
status: closed
priority: P1
opened: 2026-12-29
closed: 2027-01-01
---

`sweep::all band_closed_mixed_chain::every_edge_of_a_rounded_pocket_filleted_is_embedded_in_every_pose`
fails on main at `1d9d98c7692` (debug, the default ε, run alone, about 175 s),
at `crates/sweep/tests/band_closed_mixed_chain.rs:433`. The first pocket at
Interval, on the grid, does not fillet:

    BlendRefusal { verb: Fillet, error: Escalated { site: Chain,
        decision: FaceTrims, source: Indeterminate { margin:
        [-0.10000000000001646, 0.9174122298434175], band: 1e-9 .. 1e-8 } } }

The low end is the blend's own radius, 0.1. At `f64` both pockets pass before
it. PR 11327 found it: the row passed there on a merge with main at
`6070ea05cac` (2026-12-26) and fails alike with that PR's change and without
it at `1d9d98c7692`, so a merge between the two turned it.

**Not bisected.** The earlier row on this test,
`the-rounded-pocket-embedding-row-pins-an-edge-and-reads-a-vertex-on-main`
(closed), is another stop: there the pocket filleted, and its embedding was
refused.

**Done when** the merge that turned it is named, and the pocket fillets at
Interval again or the refusal is pinned with its reason.

## Closed (GREEN, lane C, PR 12400)

Bisected in release at 1e-9 over main's first-parent merges from `6070ea05cac` to
`d4ab7154519`: it turned at **BOXFINISH PR 11156** (merge `bd104e0bf97`, "a join
compares no two pairs whose order moves nothing"); the merge before passes. Pinned
at 1e-9 and the least ε on the FaceTrims escalation, with a P2 on BOXFINISH:
`work/boxfinish/a-rounded-pockets-fillet-at-interval-escalates-its-face-trims-since-pr-11156.md`.
Nothing traces to NEARPOINT.
