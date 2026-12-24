---
id: a-splines-parameters-are-moved-by-a-turn-to-the-nearest-piece
kind: issue
title: Params::of_curve marks every curve zero periodic, so a spline's parameters can be moved by 2 pi to the nearest piece
status: closed
opened: 2026-12-23
closed: 2026-12-24
---


## Finding

From PR 10029's review (2026-12-23), read off the code; no body is known to
reach it.

`Params::of_curve` (`crates/topo/src/injective.rs`) sets `periodic: true`
for every curve zero, a spline's included. `Params::nearest` then moves the
parameters by a whole turn, 2π, where that brings them nearer the edge's
piece. A spline's parameters repeat by its lap where it is read through its
join (`lap_width`), and otherwise by nothing, so a turn names another point
of it.

It matters only where a spline's side stands more than π from the piece in
parameter. `Along::under_graph` would then read the side as zero under the
graph at parameters that are not its own. The growth of PR 10029 refuses
that case (`Curved::misses_by_a_rounding` asks that the parameters be the
curve's own); `under_graph` itself does not.

## What a fix needs

`periodic` only where the carrier is a conic, whose parameter is an angle.
Say first whether a spline zero can stand π from the piece: the edge's
carrier would have to run over more than π of parameter.

## Closed (2026-12-24, tracker clean-up): merged into `a-spline-curve-zero-not-read-across-a-join-repeats-by-a-turn`

`a-spline-curve-zero-not-read-across-a-join-repeats-by-a-turn` now carries this finding, its evidence and what its fix needs.
