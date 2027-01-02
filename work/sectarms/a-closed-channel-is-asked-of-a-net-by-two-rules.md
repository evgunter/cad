---
id: a-closed-channel-is-asked-of-a-net-by-two-rules
kind: issue
title: Whether a spline wall closes in a channel is asked by two rules, one of which does not read the weights
status: open
opened: 2026-12-26
priority: P2
---

Found by the review of PR 11613.

`crate::curve_face::spline_face::ClosedIn` asks that the net's first and last
columns are one within the band and that their weights are equal.
`spline_net_closes`, which `chart_side_bounds` asks
(`crates/topo/src/pcurves/mint.rs`), reads the points alone, and its own page
calls it the one rule. On a wall whose last column has another weight the
section's listing keeps two lines at the seam while the trim's readers take
the channel as closed. Such a section refuses `PadsMeet` today, so no body is
known to be wrong.

A column of the same points at another weight is the same curve only where
all its weights are in one ratio, so the weights belong in the rule.

## Done when

One rule, weights included, is asked by both.
