---
id: interval-oblique-join-frame-ties-on-its-own-circles
kind: issue
title: The join order at Interval ties crossings that share u in truth: an axis-plane cut along a cylinder, and one great circle of normals per face direction under the oblique frame
status: closed
opened: 2026-10-10
priority: P2
cost: M
closed: 2026-12-24
pr: 10682
branch: boxfinish/a-second-cuts-ties-are-ties
---


Residual of `interval-steep-cut-through-cylinder-caps-refuses-order-escalated`
(PR 4224), measured by that PR's review.

**The condition.** `splitting::order::in_plane_frame` takes, off an
axis plane, `u` from the first oblique `SCHEDULE` member `r` that
projects definitely (for most normals `r = (0.5, 0.25, 1)`), and
`v = n × u`. Two crossings on one planar face of normal `m` lie along
`n × m`; that is parallel to `v` — so they share `u` in truth, and
`split_join_order_u` straddles at `Interval` — exactly where
`det(n, m, r) = 0`. One great circle of plane normals per face
direction:

| faces of normal | tie circle under `r = (0.5, 0.25, 1)` | under the old x-axis frame |
|---|---|---|
| z (cylinder caps, box tops) | `n_x = 2n_y` | `n_y = 0` |
| y | `n_z = 2n_x` | `n_z = 0` |
| x | `n_z = 4n_y` | every normal (`det(n, x, x) = 0`: the frame's `v` is `n × x` itself) |

**Measured enumeration** (the review, at `Interval`, the 62 integer
normals with components in −2..2, through the body's centre):

- the unit cylinder answers 42 on the base (`dfcd7f3504`'s x-axis
  frame) and 53 on PR 4224;
- the box answers 2 on the base and 48 on PR 4224;
- **regressions** — the cylinder at `n = (2, 1, ±1)`, `(2, 1, ±2)` and
  `(2, 1, 1.5)` answered on the base and refuses `split_join_order_u`
  on PR 4224: all on the z-face circle `n_x = 2n_y`.

Witness for this row: the unit cylinder (`z ∈ [0, 1]`) cut through
`(0, 0, 0.5)` with normal `(2, 1, 1)`, at `Interval`. (Not pinned as a
test: a pin would assert the defect.)

**The frame is discontinuous at the axis planes** (the review's
NOTE-1). `n = (1, 1e−17, 0)` is not an axis plane, so it takes the
oblique frame and its cut answers at `Interval`; `(1, 0, 0)` takes the
exact x/y frame and refuses (the axis-plane row,
`interval-axis-plane-cut-along-a-cylinder-refuses-its-rims-tie`, merged below). The
`f64` visiting order also jumps under that sub-ulp tilt — and with it
`SectionFace` completion indices (the `emit` row
`section-face-and-hole-rim-are-ordinals-over-their-group` has the
evidence).

**Absolute orientation.** The tie circles are fixed in world axes, not
in the body: a rigid motion of the body moves which of its cuts refuse.

**Candidate shapes, not weighed:**

- *A ladder over `SCHEDULE`* until every comparison of the sort
  decides, as the in-plane ray parity already walks the table. Lane
  agreement: at `f64` the exact band never straddles, so the `f64`
  lane always stops at the first member; an `Interval` lane that steps
  on would sort in a different order from the `f64` run it replays.
  Agreement needs both lanes to step on the same verdicts — e.g. a
  near-tie read at the run band at both, which brings back the
  ambiguity window DR-30 rejected (refusals where `f64` answered)
  unless the ladder steps rather than refuses in it.
- *An intrinsic or topological tie-break*: where `u` ties, order by
  something both lanes hold exactly (the null edge's discovery index,
  the crossed edge's key, `v`). The `f64` lane never sees an exact tie
  of distinct computed values, so it would have to adopt the same
  near-tie reading, with the same window cost. The other extreme is a
  fully topological order: no geometric decision, agreement by
  construction. Cost: what still reads the sweep order — the book's
  rule for faces with at most two crossings and for fixed partners an
  earlier chord parted, and `SectionFace` completion indices — has to
  be shown order-free or re-pointed.

## Slate triage (2026-10-26, CLEAVE)

- Re-banded P3 → P2: the oblique frame's order straddles at `Interval` on a great circle of normals: interval and error propagation, P2 by `work/README.md` Priority.
- Moved to HONEPOSE (`work/honepose/`) by `git mv`, id and body unchanged: the P2 track opened for in-band refusals at measured poses: a reading that lands in band where the pose is not near a decision. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

Moved from HONEPOSE to HONE on 2026-11-20, by `git mv`, when HONEPOSE merged into HONE: HONEPOSE held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONE carries.

## Merged from `interval-axis-plane-cut-along-a-cylinder-refuses-its-rims-tie` (2026-12-24, tracker clean-up)

`splitting::order::in_plane_frame` gives an axis plane the exact coordinate pair as its frame. The unit cylinder `0 ≤ z ≤ 1` cut by `x = 0.3` answers at `f64` and refuses at `Interval`: the bottom and top rims' crossings share `y` in truth, each computed through a square root, so `SplitOrderRead::OrderU` straddles by 2.66e-15. Pinned by `a_cut_along_a_cylinders_axis_refuses_its_rims_tie_at_interval` (`crates/sweep/tests/split_section_rings.rs`).

An axis plane keeps the coordinate frame because its keys are exact for exact data, which lets several null edges at one point tie Zero at `Interval`; an oblique key would round and straddle there (argued, not measured). So one fix needs both: keys that separate computed crossings which tie in a coordinate, and an exact tie for copies of one point by a topological identity.

## Closed by PR 10682

The join has no frame and no order, so there is no circle to tie on. Of
the 62 normals at `Interval`, through the body's centre, eps 1e-9, the unit
cylinder answers 62 (main 49) and the box 62 (main 50). With the centre
itself ranging over +-1e-4 the box answers 42 of 62 (main 40) and the
cylinder is as on main: no order is left to refuse there. A cylinder's
chord under a moving plane has its own row,
`work/boxfinish/a-moving-planes-chord-on-a-cylinder-reads-its-start-as-wide-as-the-square-of-the-box.md`.
