---
id: the-covers-want-is-taken-few-ulps-in-at-each-end
kind: issue
title: inward takes the cover's want few_ulps in at each end, main's slack the corner readings keep
status: open
opened: 2026-12-19
priority: P1
cost: M
---


## Finding

Found by ONEROUND's corner-readings unit, which reads every other chart
comparison of `crates/topo/src/injective.rs` three ways and keeps this
one slack of main's.

`crates/topo/src/injective.rs:3998`: `inward` takes the cover's want
`few_ulps` in at each end before `covered` reads it against an edge's
ranges, so an edge stopping within `few_ulps` of the cell's side covers
it. The reach no longer reads `inward` (it reads what an edge certainly
covers, `line_cores`); the cover does. The corner-readings prototype kept
it (`SLACK2`) with the vacuous touch.

## What closes it

The cover read three ways (an edge's end enclosure against the cell's
side), with every row the prototype's `SLACK2` turned green still green.
