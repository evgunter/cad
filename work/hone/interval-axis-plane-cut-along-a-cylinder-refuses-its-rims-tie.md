---
id: interval-axis-plane-cut-along-a-cylinder-refuses-its-rims-tie
kind: issue
title: plane_section at Interval refuses OrderEscalated (split_join_order_u) on an axis-plane cut along a cylinder's axis: the two rims' crossings share y in truth
status: closed
opened: 2026-10-07
closed: 2026-12-24
priority: P2
cost: M
---


The unit cylinder `x² + y² ≤ 1`, `0 ≤ z ≤ 1`, cut by the axis plane
`x = 0.3`, answers at `f64` (the `2√0.91` rectangle) and refuses at
`Interval`: `SectionError::Split(Join(OrderEscalated))` on
`split_join_order_u`, enclosure `±2.66e-15`. Pinned by
`a_cut_along_a_cylinders_axis_refuses_its_rims_tie_at_interval`
(`crates/sweep/tests/split_section_rings.rs`).

Cause, measured: an axis plane's join-order frame is the exact
coordinate pair (`splitting::order::in_plane_frame`, here `u = y`,
`v = z`). The plane crosses the bottom rim at `(0.3, ±√0.91, 0)` and
the top rim at `(0.3, ±√0.91, 1)`; a bottom crossing and the top one
above it are 1 apart in `v` and share `y` in truth, each computed
(a square root) to an enclosure, so `split_join_order_u` straddles.
The refusal text reads "the order of two section points is too close
to call", which is true of the order and says nothing of the points
being far apart.

**Measured vs argued.** Measured: the refusal, its payload, the pair it
straddles on, and (by PR 4224's review) that an oblique frame answers
this fixture — the plane through `(0.3, 0, 0.5)` with normal
`(1, 1e−17, 0)` is not an axis plane, takes the oblique frame, and its
cut answers at `Interval`. Argued, not measured: the cost below of
giving axis planes the oblique frame.

Why the oblique frame is not applied to axis planes (argued): on an
axis plane the coordinate keys are exact for exact data, which is what
lets several null edges at one point (bit-identical copies) tie Zero
at `Interval`. An oblique key `w·d` rounds for data that is not dyadic
at a few bits, so those copies would straddle instead. No fixture has
been run to show that trade; it is the reason to measure before
moving the frame. A fix wants both: keys separating computed crossings
that tie in a coordinate, and an exact tie for copies of one point (a
topological identity — the same vertex, or the same point record —
rather than a bit compare, which the bit-identity channel fence
forbids). The oblique frame's own residual is
`interval-oblique-join-frame-ties-on-its-own-circles`.

## Slate triage (2026-10-26, CLEAVE)

- Re-banded P3 → P2: the cut answers at f64 and its order straddles at `Interval`: interval and error propagation, P2 by `work/README.md` Priority.
- Moved to HONEPOSE (`work/honepose/`) by `git mv`, id and body unchanged: the P2 track opened for in-band refusals at measured poses: a reading that lands in band where the pose is not near a decision. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

Moved from HONEPOSE to HONE on 2026-11-20, by `git mv`, when HONEPOSE merged into HONE: HONEPOSE held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.

## Closed (2026-12-24, tracker clean-up): merged into `interval-oblique-join-frame-ties-on-its-own-circles`

One lane would do both in one change. What this row asks is carried there.
