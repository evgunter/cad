---
id: a-bent-rails-abutting-spans-over-a-box-leave-the-walks-window-undecided
kind: issue
title: Two end-to-end spans of one bent spline over a box leave the walk's window undecided, so the pair refuses
status: closed
opened: 2026-12-22
priority: P3
cost: M
closed: 2026-12-25
---

Found by BOXFINISH on PR 9750; the probes are `p13` and `p11` of
`crates/geom-brep/src/curve_pair/census_walk_probes.rs` on
`review/census-walk-2`.

Two spans of one spline that meet end to end at a parameter inside it meet
there alone, and the walk's polished pair at the cut is read under a window
(`crates/geom-brep/src/curve_pair/walk.rs`, `window`). On a spline of degree 2
over a box that window bounds nothing: its floor is poison, and the pair
escalates `curve_pair_pose_closest`. A straight rail settles.

**Measured** (2026-12-22, a quadratic from `(p, 0, 0)` by `(0.5, 0.4, 0.5)` to
`(1, 0, 1)`, spans `(0, 0.4)` and `(0.4, 1)`, band `(1e-9, 1e-8)`):

| scalar | pair | main | PR 9750 |
|---|---|---|---|
| `Sym<Interval>` | `p` exact | 1 meeting | 1 meeting |
| `Sym<Interval>` | `p = 0.5 +- 1e-9` | escalates | escalates |
| `Sym<Interval>` | `p = 0.5 +- 0.01` | out of memory at 10 GB | escalates |
| `Interval` | the cut enclosed to `1e-13` | | 1 meeting |
| `Interval` | the cut enclosed to `1e-12` | | escalates |

**What it reaches.** Two copies of a curved boxed rail that share part of
their length: their run is found, and the parts beside it abut the other
span, so the pair refuses carrying its run. Copies over their whole length
have no such part, so the boxed loft of `square_loft_doc` does not meet it.
At `Interval`, 92 of the 112 refusals in 600 draws on self-crossing cubics
were this one.

**What done is.** The two spans at `p = 0.5 +- 0.01` read their one meeting.
The cause inside the window was not traced.

## Closed (2026-12-25)

Cured by the unit of `main-red-a-boxed-lofts-two-copies-escalate-four-contacts-the-nominal-does-not`:
a meeting already found answers for its own stretch (`curve_pair::walk`, "A found meeting answers for its stretch"). The two spans at `p = 0.5 ± 0.01` read their one meeting at `Sym<Interval>`, by
`answered_rows::abutting_spans_of_a_bent_rail_meet_once_over_a_box`.
