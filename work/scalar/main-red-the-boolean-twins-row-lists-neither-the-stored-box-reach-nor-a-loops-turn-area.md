---
id: main-red-the-boolean-twins-row-lists-neither-the-stored-box-reach-nor-a-loops-turn-area
kind: issue
title: Main red, nightly only: the boolean twins row reads two margins as off scale that its list of known ones does not name
status: closed
opened: 2026-12-24
priority: P3
cost: E
closed: 2026-12-24
pr: 10769
---

`rim_dim_boolean_twins::boolean_margin_streams_scale_linearly_with_the_model`
(`crates/topo/tests/rim_dim_boolean_twins.rs`, a row that only the nightly's
probe features build) is red on main at `e28ccfcdf6c`. It wants the millimetre twin
and the metre twin of two box subtracts to decide at margins that scale by a
thousand. Two do not, and `KNOWN_NONLINEAR` names neither:

- `geom_brep::SessionBoxRead::StoredReach`: 731293.44 against 731289.44. It is
  a length against the fixed box extent, as `Reach` is, which the list does
  name (`docs/predicate-dimension-audit.md`, note N10). It came with
  ONEROUND's PR 9580.
- `topo::LoopTurnRead::Area`: 1.999992e-6 against 1.999999992, a ratio of a
  million. It is an area. It came with SCALAR's PR 10435.

It is red the same way on main just before EMBED's PR 8634 landed (`4d3ef61c2d1`).

## What would close it

The first goes on the list beside `Reach`, for the same reason. The second is
to be read: whether that margin is meant to be compared as an area, in which
case the row should hold it to the square of the scale, or is an area read
against a band of lengths, which would be the defect that the row looks for.

Found by EMBED at a landing.

## Closed by PR 10769 (2026-12-24)

Both margins are what they should be, and the row now says so.

- **The area is read for its sign alone**, against `Band::enclosure_sign()`,
  so it has no scale to keep. `MarginSample::reads_sign_only` knew
  `Band::least()` and not that second band, which holds a margin against no
  tolerance either. It knows both now, so a decision on either is compared by
  its verdicts. No area is read against a band of lengths there: the sum is an
  area less ε times a length, and ε does not scale with the model, which is why
  the ratio was neither a thousand nor quite a million.
- **`StoredReach` is a length against a fixed extent**, as `Reach` is, and
  stands beside it on the list and in the audit's note N10.
