---
id: the-control-tongues-pair-a-g-refuses-departure-at-interval-at-eps-1e-12
kind: issue
title: The control tongue's pair A, G refuses Uncertified Departure at Interval at ε 1e-12, on main at c06d756d19 as on embed/rest-of-an-edge
status: open
opened: 2026-12-20
priority: P2
cost: M
---

Found by `embed/rest-of-an-edge`'s fix pass (PR 9669) while running the
slow rows at every ε row. The slow row
`tongue_rows::at_interval::rows::the_control_tongue_is_never_told_it_crosses`
(`crates/topo/src/tongue_rows/rows.rs`, the row at :247; the pair
assertion at :266) fails at `CAD_TOLERANCE_EPS=1e-12`:

    A, G at Interval: Refused(Uncertified { a: FaceKey(7v1), b: FaceKey(9v1), shared: Edge(EdgeKey(17v1)), arm: Departure })

- **Not the rest branch's.** It is red the same way on main at the
  branch's merge base `c06d756d19` (gate profile, opt-level 1, this
  box). Its `at_f64` twin passes there (27.8 s).
- On the branch it is red with the part ask's stall on and off alike.
  The refusal is the walk's (the departure certificate at the shared
  edge, after the asks beside what the faces share pass), not an ask's.
- At ε 1e-9 the row is green. The 1e-12 row is the nightly's.
- The pair A, G was traced at 1e-9 by the closed EMBEDCORNER row
  `work/embedcorner/the-control-tongues-needle-face-is-never-presented-beside-its-corners.md`
  (PR 9512). Whether this 1e-12 refusal is the same shape is not traced.

Not checked: origin/main's head (`553da751c4`), and whether the
nightly already shows this row red.

## 2026-12-23: B, G at the same leg, once no run gates a cell (`embed/no-run-gate`, PR 8537)

The row is now `tongue_rows::*::the_control_tongue_is_embedded`: the
whole tongue is `Embedded` at both scalars at ε 1e-6 and 1e-9, and at
`f64` at 1e-12. At `Interval` at 1e-12, as built (no other pose builds
there):

- `A`, `G` refuses `Uncertified { Departure }` at edge 17v1 after 169
  splits, as above;
- `B`, `G` spends the pair budget (65,533 splits, 100 s with the whole
  body's ask). Main refuses it at once as `OpensWithinBand`, a refusal
  that rested on the lever and is gone with it;
- `A`, `F` and `B`, `F` are `Embedded`.

The row holds those two pairs and the body to a refusal at that leg,
under a budget of 4,096 pairs. Not traced: which reading leaves the
sides unsigned there. The needle is `6e-11` across at that ε, so a
rounding of the box arithmetic is the first thing to ask.
