---
id: the-pair-polish-takes-a-metres-long-step-on-collinear-tangents
kind: issue
title: The pair polish takes a metres-long Gauss-Newton step on tangents parallel to rounding, so a pair just past the ring stays unpolished and escalates
status: open
opened: 2026-12-22
priority: P2
cost: M
---

Found by BOXFINISH on PR 9750.

`curve_pair::polish::pair_held` solves the Gauss-Newton system by dividing
by `|da × db|²`, and takes the least-norm step along the common tangent
(`least_norm`) only where that division gives no finite number. On two
collinear tangents rounding leaves `sin²` near `1e-33` and not zero, so the
step is finite and metres long. `walk::step_taken` drops it, and the pair is
read where it started.

**Where it bites.** Two spans that abut on one straight stretch of a
polyline. Their meeting is found, at the ends. A pair of pieces beside it
whose middles lie just over the band's escalation apart does not clear; one
side is held at the cut and the other stays at its piece's middle, `1.01e-8`
to `1.07e-8` m away, outside the found meeting's ring. The tangents bound no
basin, so the window is undecided and the pair escalates
`curve_pair_meet_window`.

**Measured** (2026-12-22, `f64`, band `(1e-9, 1e-8)`, 1,000 random degree-1
polylines each, with each piece cleared by its own stretch's speed):

| pair | refuse |
|---|---|
| two abutting spans | 14 |
| two spans that share a run, whose parts beside it abut the other span | 20 |

Most are this; four of the 34 spend the piece budget instead and were not
traced. Four of the window refusals were traced, all alike: `sin²` `6.9e-34`,
`2.2e-33`, `1.1e-32` and `1.9e-33`, steps of `18.5`, `2.8`, `1.0` and `5.2`
m. A refusal beside a run still carries the run.

**A fix.** Take `least_norm` where the system is singular to rounding, on a
derived rounding charge on `sin²` and not a tuned number: it moves the pair
along the common tangent onto the cut, where the ring takes it. Not tried.
It reaches the closed forms' polish too (`pose`), so conic pairs. A polished
pair is a place to read and no verdict, so a wrong choice costs an
escalation and no answer.

**A second shape under the same row, not traced.** A spline that crosses
itself at the parameters `e` and `l`, its whole span against a copy's from
`l` on: the two share the run from `l`, and the part before it passes through
the run's end inside, at `e`. The crossing is read there and the refusal
carries it (`beside`), but the walk of the part still escalates
`curve_pair_meet_window`, its window's lower bound `-inf` (no basin), so the
pair refuses where it could settle. Whether the step above is its cause is
not known: the part has a transverse branch at that point as well as the
collinear one. The case is
`one_spline_rows::a_crossing_inside_a_part_at_its_cuts_point_is_not_dropped`.
