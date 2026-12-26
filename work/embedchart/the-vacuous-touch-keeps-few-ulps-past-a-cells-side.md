---
id: the-vacuous-touch-keeps-few-ulps-past-a-cells-side
kind: issue
title: vacuous reads a line within few_ulps past a cell's side as touching it, a slack the corner readings keep
status: closed
opened: 2026-12-19
closed: 2026-12-26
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

A stored line is read here by its NEAR bound alone, so one enclosed wider
than the slack touches the cell though its value may lie farther off by the
enclosure's width. The README's reading of a cell every value of a line is
past ("holds none of the face") grants that; what it leaves out is another
line of the face between the two, closer to the first than its enclosure is
wide. No body with one is known. The width is not asked.

## What closes it

The vacuous reading's touch read three ways, with every row the
prototype's `SLACK2` turned green still green.

## How it closed

`vacuous` asks the line's bounds against the cell's exact side: a line
touches where every value of it does, or where one value does and the line is
no wider in metres than a joint concedes (`injective::joint::ThinLine`). The
`few_ulps` is gone from it, and a pose's line is read by the same rule.
