---
id: a-measurements-offered-number-is-rounded-to-three-figures-by-hand
kind: issue
title: The number that a refused measurement offers is rounded to three figures by a routine of its own
status: open
opened: 2026-12-24
priority: P3
cost: E
---

From ux, found in the review of PR 10547. Nothing that a person reads is wrong.

`crates/topo/src/props.rs`, `three_figures` (and `rounded_up`, `rounded_down`
over it), finds the neighbouring three-figure number by nudging the value by
half a percent and by one percent and reading the text back. `quantity` has the
door for it, exact and one call: `UnitDef::decimal(x, 3, Rounding::Up)`, or
`Rounding::Down`, of the unit that the number is told in.
