---
id: evaluation-has-no-resident-cache
kind: issue
title: Evaluation has no resident cache: the memo is only the prior Evaluation that the caller hands back
status: open
opened: 2026-12-23
priority: P3
cost: H
---

## What

Disclosed at `docs/DESIGN.md:2170`. A caller who does not keep the last
`Evaluation`, or who goes back to an earlier state, pays for every node
again.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

A cache keyed as the memo is outlives one evaluation, with a stated
bound on its size, or a measurement shows that it would save nothing.
