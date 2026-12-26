---
id: evaluation-has-no-resident-cache
kind: issue
title: Evaluation has no resident cache: the memo is only the prior Evaluation that the caller hands back
status: closed
opened: 2026-12-23
priority: P3
cost: H
closed: 2026-12-25
pr: 10917
---

## What

Disclosed at `docs/DESIGN.md:2170`. A caller who does not keep the last
`Evaluation`, or who goes back to an earlier state, pays for every node
again.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

A cache keyed as the memo is outlives one evaluation, with a stated
bound on its size, or a measurement shows that it would save nothing.

## Closed (2026-12-25)

`KeptResults` (`crates/editor-core/src/eval/resident.rs` over `kept.rs`) holds the results of an open document past the run that made them: what the last three committed runs used, and one version more of each node. The viewer evaluates over it (`evaluate_kept`). A script through Python is still served from a prior evaluation (`work/ux/a-script-has-two-ways-to-be-served-an-earlier-runs-results.md`).
