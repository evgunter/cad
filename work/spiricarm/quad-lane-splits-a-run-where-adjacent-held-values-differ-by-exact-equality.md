---
id: quad-lane-splits-a-run-where-adjacent-held-values-differ-by-exact-equality
kind: issue
title: props::quad_lane decides that two adjacent rows are one line by exact equality of their held values, so two rows of one line a rounding apart read as two sides
status: open
opened: 2026-12-01
priority: P3
cost: M
---


## Finding

Read, not measured: from the two designers who weighed EMBED's row
`a-vertexs-reading-on-an-edge-is-spelled-privately-by-each-reader-that-joins-at-it`
(2026-12-01, `[ev]` PR 7991). Filed by the EMBED orchestrator.

`props::quad_lane` (`crates/topo/src/props/quad_lane.rs`) groups a
loop's chart images into the sides of a region. It decides "these two
adjacent rows hold one line" by comparing their held values exactly
(`exact_value(..) == Some(value)`). Two rows of one line can state
values a rounding apart at rest: the embedding certificate met
`v = 0.0` beside `v = 4.0e-16` on a mirrored disc's rim (PR 7322's
review, its MAJOR-1). On such a pair this reader would see two sides
where there is one.

**Not known:** whether rows on a NURBS face, the faces this reader
serves, can disagree at rest. PR 6975 argues that minted lines are
exact; split and derived rows were not checked.

## What a fix needs

First the measurement: a NURBS face whose loop has two adjacent rows on
one line stating different held values (a split, then a mirror or a
re-derivation), read through `quad_lane`. If it exists, run membership
is the lift's structure (`Lift::runs`), never a comparison of values,
which is the rule PR 7991 puts to Ev for the embedding certificate.
