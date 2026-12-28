---
id: a-seamless-face-round-a-closed-spline-wall-is-refused-by-the-embedding-question
kind: issue
title: A seamless face round a closed spline wall is refused by the embedding question
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

`topo::clearance::embedded` refuses every solid with a face that winds a closed
spline wall and has no edge along its seam: a tube's wall between its two rims,
`topo::test_support::barrel_solid_wrapped_once` with `seamless` set. The
refusal is typed, `Unsupported`, "a face that winds a spline chart that may
close, with no edge along its seam" (`window_once`,
`crates/topo/src/clearance.rs`). The solid is valid and tier 3 passes it. A
clearance from such a wall is answered.

Before PR 10576 refused it, the answer was `Crosses`, at `(0, 0)` and `(1, 0)`,
which are one point: such a face was read over the chart's knot domain, which
holds the seam at both its ends.

The rows that pin it are `a_seamless_wall_closed_in_u_is_refused_typed` and
`a_seamless_wall_closed_in_v_is_refused_typed`
(`crates/topo/src/clearance/closed_wall_window_rows.rs`).

## Why the window alone does not answer it

Any lap has two ends, and the face runs through them. The cells at the two ends
share no edge, so the walk reads them by distance, and the distance is 0 at two
stations a lap apart. On an analytic carrier the walk knows a turn
(`injective::periodic`); a free-form chart has none.

## Fix

Two readings, both by the lap:

- **The certificate.** Two cells of one face, the second laid in the first
  one's lap, are one to one where the wall is over the hull of the two, as in
  `a-face-wrapped-once-round-a-closed-spline-wall-is-refused-at-its-own-cut`.
- **The witness.** Two stations that are one place of the wall a whole number
  of laps apart are one point, and no crossing. Without it the walk is told a
  crossing before its cells are small enough to certify.

## Done when

The solid is `Embedded` with every face asked, in `u` and in `v`, and a tube
that crosses itself is still told so.
