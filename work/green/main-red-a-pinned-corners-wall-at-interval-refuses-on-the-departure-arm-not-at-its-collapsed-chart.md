---
id: main-red-a-pinned-corners-wall-at-interval-refuses-on-the-departure-arm-not-at-its-collapsed-chart
kind: issue
title: main red: a pinned corner's wall at Interval refuses Uncertified on the departure arm at its pole vertex, where its row pins CollapsedChart
status: open
opened: 2026-12-13
priority: P1
---


## Finding

Found by review B of PR 9186 (lane banded-meridian), 2026-12-13, run
locally on main `d605af56e6` and on the PR head alike.

`sweep::all`
`a_wall_against_itself_at_its_collapsed_side::a_pinned_corners_wall_refuses_at_its_collapsed_side_at_interval`
(`crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs`,
`refuses_at_its_side`) asserts the body's question ends
`EngineRefusal::CollapsedChart` at the wall's pole. It ends
`Uncertified { a: 3, b: 6, shared: Vertex(1), arm: Departure }`
instead: the same faces and vertex on main and on the PR head, so PR
9186 did not move it. The row is in the slow set, so only the nightly
runs it; the `f64` sibling was not reported red.

Not traced: whether the walk now reaches a two-face pair at the pole
before the self-pair at `Interval` (an ordering change), or the pair
refuses where it should hold. The row
`work/embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate.md`
names this test as one that turns with that certificate.
