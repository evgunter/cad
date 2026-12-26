---
id: the-vacuous-touch-keeps-few-ulps-past-a-cells-side
kind: issue
title: vacuous reads a line within few_ulps past a cell's side as touching it, a slack the corner readings keep
status: open
opened: 2026-12-19
priority: P1
cost: M
---


## Finding

Found by ONEROUND's corner-readings unit, which reads every other chart
comparison of `crates/topo/src/injective.rs` three ways (an enclosure
against a cell's exact side) and keeps this one slack.

`crates/topo/src/injective.rs`, `fn vacuous`: it reads a line as touching
the cell where its near bound (a pose's far bound) lies within
`few_ulps` past the cell's side. Read three ways, a line touches where
its enclosure holds the side. The corner-readings prototype kept this
slack (`SLACK2`) with the cover's, and the landing reading keeps it.

How wide the line itself is, is asked since 2026-12-26: a line touches by
every value of it, or by one value where it is no wider in metres than a joint
concedes (`injective::joint::ThinLine`). Until then a stored line touched by its
near bound at any width. What is left is the few ulps.

## A body that needs them

With the few ulps taken off and nothing else changed, one body of the
suites is lost: `a_reflex_corner_on_a_cells_side`'s
`the_notched_half_donut_is_embedded_at_f64`, mirrored across a generic plane,
at ε `1.37e-12`. It runs out of pairs (65,536) between faces `4v1` and
`9v5`; with them it holds in under 5 s. At `f64` a line and a cell's cut are
points, so where they are two readings of one value they can stand a rounding
apart, with no enclosure to hold the difference. At the default ε the fast
sets and the 245 slow rows of the two crates pass without the few ulps.

## What closes it

The vacuous reading's touch read against the cell's exact side, with that body
still embedded: the cell cut at the line's own value, or the line placed
once and read there by every reader.
