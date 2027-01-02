---
id: a-bend-notched-at-half-its-turn-refuses-in-every-pose-at-interval-at-the-least-eps
kind: issue
title: A torus bend notched at half its turn is refused at Interval at eps 1.37e-12 in every pose, on main, and embeds at 1e-9
status: open
opened: 2026-12-27
priority: P2
cost: M
refs: [the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12]
---

## Finding

Found by the review of PR 9588 (ONEROUND's corner readings) and read again on
main `13a85d357f`, at `Interval`, `CAD_TOLERANCE_EPS=1.37e-12`. All eight
bodies below are `Embedded` on the same main at 1e-9, in 241 to 359 splits, and
the review read them so at 1e-6 too. The corner readings do not change the answer:
the review read the four of the wider bend refused with and without them.

**The bodies.** A tube of `R` = 2, `r` = 0.3 about the `y` axis is bent through
1 or 2.1 radians. The box `x` 1.5 to 2.5, `y` 0.1 to 1.5, `z` -0.9 to 0, turned
about `y` by half the bend, is subtracted. So one side of the notch lies in the
plane of a meridian at half the turn. Four poses: as built, turned by 0.7 about
(2, 3, 6)/7 through (0.3, -0.2, 0.1), moved by (60, -80, 0), and mirrored. Asked
through `topo::clearance::embedded` with 65,536 pairs and the default depth.

| bend | pose | refused | pair | across | splits |
|---|---|---|---|---|---|
| 1 | as built | `Departure`, depth | plane `1v3`, torus `7v7` | circle `22v1` | 824 |
| 1 | turned | the pair budget | plane `6v3`, torus `7v7` | | 65,514 |
| 1 | moved | the pair budget | plane `6v3`, torus `7v7` | | 65,517 |
| 1 | mirrored | `Departure`, depth | plane `6v3`, torus `7v7` | circle `10v3` | 2,795 |
| 2.1 | as built | `Departure`, depth | planes `8v1` and `9v1` | line `16v3` | 1,071 |
| 2.1 | turned | `Departure`, depth | torus `3v1`, plane `7v3` | circle `9v5` | 1,876 |
| 2.1 | moved | `Departure`, depth | torus `3v1`, plane `7v3` | circle `9v5` | 1,541 |
| 2.1 | mirrored | `Departure`, depth | torus `3v1`, plane `7v3` | circle `9v5` | 1,883 |

Nothing was traced. The torus against a plane across a circle has the shape of
`the-torus-carriers-value-on-a-planes-shared-curve-is-enclosed-past-the-band-at-1e-12`.
The pair of planes across a line, on the wider bend as built, has not.

The probe is `review/corner-readings/probes/bodies.rs` at `976cb364be`
(`oneround/review-corner-readings-fcaa1dbd`), `zz_bodies_interval_2`.
