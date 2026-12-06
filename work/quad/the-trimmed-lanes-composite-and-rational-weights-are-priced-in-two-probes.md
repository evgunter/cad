---
id: the-trimmed-lanes-composite-and-rational-weights-are-priced-in-two-probes
kind: issue
title: The trimmed lane's composite and rational piece weights were priced in two probes, so their ratio spreads 1.57–4.0× where one probe reads 2.2–2.5×
status: open
opened: 2026-11-30
priority: P2
cost: E
---


Filed from PR 7881's review.

## What

`props::quad::trimmed` `w_trimmed_rational` was measured in one probe and
scaled to `w_trimmed_composite`'s table by that probe's own re-reading of
the polynomial piece. In that probe the rational piece cost 2.2–2.5× the
polynomial one at every bidegree. The re-reading spread over 593–1 392
weight a millisecond against the composite table, so the tables' own
ratio runs from 1.57× at (1, 4) to 4.0× at (5, 1). The arms' relative
round budgets carry that spread.

## Fix

Re-measure both tables (and `w_trimmed`, the exact arm's) in one probe on
one build, and state the scale once.
