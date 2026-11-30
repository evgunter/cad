---
id: a-near-degenerate-slide-span-passes-and-its-settle-overflows
kind: issue
title: Two slides along read directions 1e-8 apart pass the span verdict, and the settle's motion overflows (Motion NonFinite Translation) instead of refusing typed
status: open
opened: 2026-11-30
priority: P2
cost: M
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
