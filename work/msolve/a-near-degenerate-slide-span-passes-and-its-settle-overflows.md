---
id: a-near-degenerate-slide-span-passes-and-its-settle-overflows
kind: issue
title: Two slides along read directions 1e-8 apart pass the span verdict, and the settle's motion overflows (Motion NonFinite Translation) instead of refusing typed
status: closed
opened: 2026-11-30
closed: 2026-12-01
priority: P2
cost: M
branch: formwords/settle-by-the-sum
---


Found by PR 7922 (formwords), on a datum. Plane-mate a datum flush on a
cap `1` from the origin, with two slides along read directions: a datum's
`x`, and that `x` spun `α` about its `z`. At `α = 1e-6` the datum lands, and
at `α = 1e-12` it refuses `MateFault::NoChart { why: ReadSlidesDoNotSpan }`.
At `α = 1e-8` the span verdict passes (it is levered over the bundle's arm,
here about `1`), and the evaluation fails with
`NodeErrorKind::Motion(NonFinite(Translation))`: the settle's solve over two
directions `1e-8` apart overflows where it should either land or refuse
typed. The same arm and verdicts run on main (the datum's settle arm is
unchanged by 7922), so this is a settle defect, not the datum's. Run on origin/main `ace1ffb9fc` by the 7922 delta reviewer: 1e-6 and 1e-7 ok, 1e-8 `Motion(NonFinite(Translation))`, 1e-9 to 1e-12 `NoChart`, the same as on the branch.

Driven by a probe in `crates/editor-core/tests/datum_carriage.rs`. The row
committed there pins only `1e-6` and `1e-12`.

At `CAD_TOLERANCE_EPS=1e-12` the same probe overflows at `α = 1e-9`
(`100·Kε`), where the span verdict passes by two orders. So the window runs
from `Kε` up to about `1e-8`, whatever `ε` is. It reads like a conditioning of
the settle's solve over two directions that close, which no verdict bounds,
rather than a band edge.

**Closed (formwords/settle-by-the-sum).** The cause: the independence
verdict reads `sin α`, about `1e-8`, and passes. The settle then solved
the slides' Gram system and divided by its determinant `1 − cos²α`,
which at `f64` is exactly zero below about `α = 1.5e-8`. The guard
`exactly_zero` is false at `f64` by design, so the solve computed `0/0`.

The fix: a mated settle now places by the sum `[placement.values]`
ratifies. The copy stands at the mate's seat, its translation less its
part in what the mate leaves (`Chart::part_left`), plus each slide's
value along its direction. Nothing divides. One direction, or the
chart's own orthonormal axes, keep the dot-product path, which never
divided (`mate::value::settle`). The verdicts and their levers are
unchanged.

Rows:
- `datum_carriage::a_datums_nearly_parallel_read_slides_place_it_at_their_sum_or_refuse_typed`
  sweeps `α` from `1e-2` to `1e-14`. Past the verdict's edge the datum
  lands within `Kε` of the closed-form sum; below the edge it refuses
  `ReadSlidesDoNotSpan`; no `α` overflows. On main it is red at `ε` 1e-9
  and 1e-12. At 1e-6 the edge lies above `1.5e-8`, so the window is
  empty, and the row asserts that.
- `mate::value::tests::the_sum_of_read_slides_agrees_with_the_gram_solve_where_it_is_posed`
  checks parity against the solve, within `ε`, at angles where the
  solve's own rounding fits the band.
