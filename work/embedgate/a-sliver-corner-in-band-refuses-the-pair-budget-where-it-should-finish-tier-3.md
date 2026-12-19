---
id: a-sliver-corner-in-band-refuses-the-pair-budget-where-it-should-finish-tier-3
kind: issue
title: A sliver corner at an in-band angle refuses on the pair budget where its row expects it to finish at tier 3
status: open
opened: 2026-12-17
priority: P2
cost: E
---

## Finding

CI's `test (kernel)` job on PR 9553 (run 50141295039, job 154615775132, head `dd8728c2c3`, default ε, `--profile ci`) reds
`topo::all a_doubled_line_does_not_revert::a_sliver_corner_refuses_unrecorded_on_one_line_and_finishes_at_an_in_band_angle`
(`crates/topo/tests/a_doubled_line_does_not_revert.rs:1040`, "in band: arm 15
ε at 30°"). The row expects `Ok(Tier3)`, and the gate answers
`Err([EmbeddingUncertified { refusal: Budget { Pairs { 65536 }, a: 3v1, b: 7v1 } }])`.
The same red appears in a local topo run on PR 9542's branch merged with
the gate (2026-12-17).

`work/embedcorner/a-short-arm-straight-pair-passes-tier-3-silently-though-its-sense-is-undecided.md`
names this test as the pin of its sliver prisms, not as a red.
`work/embedgate/a-planar-slit-keel-or-pinch-inside-one-solid-reads-as-a-crossing-at-the-gate.md`
names `a_doubled_line_does_not_revert`'s refusing rows, not this one, which
should finish.

The refusal kinds involved (`EmbeddingUncertified`, `SelfContactUnread`, `BoundaryMeetsItself`) exist only on the gate: none appears in `crates/` on main `2bc8597ba0`, the gate's last main merge. So the gate's at-rest gate brought it. Which gate merge first turned it red has not been traced.

## Fix

Trace the pair `3v1`/`7v1` the budget is spent on.
