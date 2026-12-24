---
id: the-vacuous-touch-keeps-few-ulps-past-a-cells-side
kind: issue
title: vacuous reads a line within few_ulps past a cell's side as touching it, main's slack the corner readings keep
status: open
opened: 2026-12-19
priority: P1
cost: M
---


## Finding

Found by ONEROUND's corner-readings unit, which reads every other chart
comparison of `crates/topo/src/injective.rs` three ways (an enclosure
against a cell's exact side) and keeps this one slack of main's.

`crates/topo/src/injective.rs:5673`: `vacuous` reads a line as touching
the cell where its near bound (a pose's far bound) lies within
`few_ulps` past the cell's side. Read three ways, a line touches where
its enclosure holds the side. The corner-readings prototype kept this
slack (`SLACK2`) with the cover's, and the landing reading keeps it.

## What closes it

The vacuous reading's touch read three ways, with every row the
prototype's `SLACK2` turned green still green.
