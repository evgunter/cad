# NURBS — the plan

the spline, net and fit doors: knot insertion and splits, the net-state reads, wide-parameter evaluation, and fit doors that refuse for reasons that are not geometric

Opened 2026-09-20 by PROPS's priority-seam cut
(`work/README.md`, Track size). Worked 2026-10-09 to 2026-10-21; its
wave 1 and wave 2 rows are done (the log has each merge). Handed back
`ready` on 2026-10-21 under the stopping rule
(`memories/orchestration-model.md`): no P0 or P1 row is dispatchable.
On 2026-10-26 the tracker sweep merged KNOT (cut from FLUX onto the
same spline ground on 2026-10-10, nothing dispatched) into this track.

## The slate

**20 budget points** in the open rows below. Only P0 and P1 rows count
against the ceiling of 30 (`work/README.md`, Track size).

| pri | item | cost | what it is |
|---|---|---|---|
| P2 | `nurbs-interval-ders-at-a-wide-parameter-grows-with-translation` | M | `NurbsSurface::ders` at a wide `Interval` parameter carries the net's translation in its width |
| P3 | `nurbs-curve-interval-eval-loses-the-partition-of-unity-over-a-wide-t` | M | a curve's eval at a wide `t` keeps no `Σ Nⱼ = 1` |
| P3 | `equal-split-points-insert-a-value-twice-on-a-narrow-span` | M | the split schedule's rounding refuses a narrow span |
| P3 | `elevation-past-degree-ten-agrees-to-1e-11-with-no-bound` | M | design: refuse past the estimated bound, or carry the estimate |
| P3 | `implicit-composite-refuses-a-net-whose-weights-sit-near-the-bottom-of-f64` | E | read the composite on `unit_scale_exact`'s weights |
| P4 | `net-refinement-copies-the-differencing-skeleton-and-the-plan-ratio-is-optional` | M | four per-line loops; `Step::Combo.ratio` optional |
| P4 | `the-approximation-refit-solves-banded-normal-equations-densely` | M | dense Cholesky on a banded system |
| P4 | `unordered-fit-parameters-refuse-as-a-count-mismatch` | E | `check_ordered` refuses as `ParamCountMismatch { n, n }` |
| P4 | `ring-refinement-inserts-one-point-per-plan-over-the-whole-net` | M | deferred |
| P4 | `the-integral-arm-reads-below-the-rational-arm-on-an-equal-weight-net` | M | deferred |
| P4 | `the-integral-meters-piece-refinement-is-not-monotone` | M | deferred |

## Order

- The P2 row first: the `ders` door answers for an enclosure's dependency
  rather than the geometry at a wide parameter. Its first question is
  whether the evaluation lane owes a translation-invariant enclosure at
  all, or is a thin-parameter door that should say so. Its curve-side
  sibling is the partition-of-unity row, which wants the same answer.
- `equal-split-points-insert-a-value-twice-on-a-narrow-span`: its item
  carries the repair shape and what moves (two refusal arms become
  bug-only, the seed arm's door row moves).
- The elevation row is a design fork. Its item records step 0's
  measurements (the certified ring bound is unusable past degree about
  4; the first-order estimate tracks within 10–10³) and the ruling that
  the bound is the estimate, worded "estimated". Whether a disagreement
  past it refuses or carries goes through the two-designer weighing
  before Ev.
- The fit rows (`unordered-fit-parameters…`,
  `the-approximation-refit…`) are independent of the rest.

## Review posture

The repo-wide tiers (`memories/orchestration-model.md`). Each unit's
tier and reason are recorded in the log at dispatch. KNOT's posture
holds for its rows: a spec requires a decide where it would otherwise
assert a premise, and a narrower bound is not evidence a width fix is
right; containment, tested against exact arithmetic, is.
