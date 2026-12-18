---
id: main-red-a-pinned-corners-wall-at-interval-refuses-on-the-departure-arm-not-at-its-collapsed-chart
kind: issue
title: main red: a pinned corner's wall at Interval refuses Uncertified on the departure arm at its pole vertex, where its row pins CollapsedChart
status: closed
opened: 2026-12-13
priority: P1
closed: 2026-12-17
pr: 9519
branch: green/sweep-pins-1217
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

## Which merge (PICKUP, 2026-12-15)

Bisected on hosted probes (`probe.yml`, package `sweep`, the row's exact
name, slow set, default ε), one per first-parent merge of main from
PR 8720's merge (`eb3ce4a2f6`, where the row was added, green) on: green
at `c9785445b4` (PR 8839, run 49616011102), red at `be5b39f569`, the
merge of **PR 8893** (`embedsmooth/spline-pole`, run 49616024741), with
this row's payload, `Uncertified { a: 3, b: 6, shared: Vertex(1), arm:
Departure }`.

PR 8893 makes the departure arm read a spline net's collapsed side as a
collapsed side of the chart (`injective.rs` `singular_ends`' spline
arm), as it reads a sphere's pole. Its own witness moved the same way:
pairs of the dome's quarters sharing a meridian went from
`Budget(Pairs)` to `Uncertified { Edge, Departure }`. So the pinned
corner's two-face pair at the pole is now presented and asked, and at
`Interval` it refuses before the walk reaches the wall's self-pair
(`CollapsedChart`). The `f64` sibling still ends at `CollapsedChart`.

Still open, and the reason PICKUP did not take the row: whether `Interval`
failing to hold that pair is the honest kernel limit of a wider lane at
a point where the chart's derivative vanishes (re-pin the row, naming
it), or the departure arm should hold it as `f64` does (a defect PR
8893's lane owes). A note is on EMBEDSMOOTH's log.

## Closed (2026-12-17, PR 9519)

Pinned at main's reading. Hosted probes on main `5e043ae29` read the
row red at the default ε, 1e-6 and 1e-12 alike: "as built" refuses
`CollapsedChart`, and the pose turned about a generic axis refuses
`Uncertified { a: FaceKey(3v1), b: FaceKey(6v1), shared: Vertex(VertexKey(1v1)), arm: Departure }`.
The row is pinned at every ε (`test_utils::pinned_red::row`) on that
pose and refusal. The question this row left open, hold or re-state, is
EMBEDSMOOTH's:
`work/embedsmooth/the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it.md`.
