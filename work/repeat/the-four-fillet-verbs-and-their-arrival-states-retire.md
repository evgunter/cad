---
id: the-four-fillet-verbs-and-their-arrival-states-retire
kind: unit
title: The four fillet verbs and their arrival states retire, and every caller writes the one verb
status: parked
opened: 2026-12-26
priority: P1
cost: H
parent: the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to
blocked_on: [one-fillet-verb-draws-every-piece-at-its-own-step, arc-onto-names-its-arrival-direction-in-its-target, the-entry-is-one-value-start-p]
---

A cut of `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`, stacked on `one-fillet-verb-draws-every-piece-at-its-own-step` and landing with it.

- `fillet_one` becomes `fillet`. **Deleted**: `fillet(r)`, `fillet_arc`,
  `arc_fillet`, `arc_fillet_arc`, `FarEndTo`, `CloseTo`, every
  `RadiusArrival*`, `ViaArrival*` and open-fillet state, the arrival
  rows of `.at`, `.angle` and `.toward`, and the refusals
  `ArcLegOnOpenFillet`, `ArcLegOnBoundArrival` and
  `SeamRetrimsArcFirstSide`.
- **Deleted with them: `Open`**, and its two rows
  `Open.arc_fillet(Center { c, winding, p }, r)` and
  `Open.arc_fillet_arc(…)`, whose spec's `p` is the entry point. They are
  called at about 90 places in 42 files, most of them profile tests, and
  also the tour's rocker, `docs/GUIDE.md` and the Python tests. Each is
  rewritten to what PATHS §2 *Fillet* means by an arc `from` at a plain
  point. Where a derived centre moves a bit, the PR says so.
- With them go what only they wrote: `Walk::pending`, `resolve`, `land`,
  `bound_arrival`, `Scheduled::trails`, `Core::pending`,
  `Core::bound_run_out`, `Settles::Retrim`, `Due::Retrim`,
  `Core::first_seg` and `FilletConstruction::arrival`.
- **Python**: `fillet(from_, r, to, /)`, `Ahead`, `Line.along`,
  `Line.ends_at`, `Arc.center`, `Arc.radius`, `Arc.via`.
- **The viewer**: one `Verb::Fillet` with `from` and `to` pickers.
  `fresh_step` seeds a complete `to` from the prefix replay's tip.
- **Trace**: `AlongTrace` names its own face and crossing.
- The names README, the guide, the north-star audit and `pncad.pyi`
  change with it. A far-end side is named `{fillet, RunOut}`.
- `a-close-to-start-lists-a-leg-it-never-draws` closes here.

**Done when** a grep for each deleted name finds none, and every
re-blessed golden is listed with what moved.

Review: single, full. The claims to falsify are that no caller's geometry
moved unexplained, and that each deleted name is gone and not renamed.
Difficulty L.
