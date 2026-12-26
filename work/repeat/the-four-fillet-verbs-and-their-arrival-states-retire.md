---
id: the-four-fillet-verbs-and-their-arrival-states-retire
kind: unit
title: The four fillet verbs and their arrival states retire, and every caller writes the one verb
status: parked
opened: 2026-12-26
priority: P1
cost: H
parent: the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to
blocked_on: [one-fillet-verb-draws-every-piece-at-its-own-step, arc-onto-names-its-arrival-direction-in-its-target, the-entry-is-one-value-start-p, which-crossing-a-fillet-rounds-where-its-sides-meet-twice]
---

A cut of `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`, stacked on `one-fillet-verb-draws-every-piece-at-its-own-step` and landing with it.

- `fillet_one` becomes `fillet`. **Deleted**: `fillet(r)`, `fillet_arc`,
  `arc_fillet`, `arc_fillet_arc`, `FarEndTo`, `CloseTo`, every
  `RadiusArrival*`, `ViaArrival*` and open-fillet state, the arrival
  rows of `.at`, `.angle` and `.toward`, and the refusals
  `ArcLegOnOpenFillet`, `ArcLegOnBoundArrival`,
  `FarEndAnchorWithoutFillet` and `SeamRetrimsArcFirstSide`.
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

## Shared with SELFREF

- **Points.** `selfref/point2-argument` makes each point argument of a
  stored step one `Point2` variable. The points of the stored `fillet`
  (`ends_at`, `center`, `via`, a pose's point) become the same kind.
  Whichever lands second merges the other.
- **`Start`.** What a document stores for a reference to the chain's entry
  is SELFREF's question
  (`work/selfref/a-profile-program-refers-to-its-entry-and-its-own-copy.md`,
  which goes to Ev). So the stored `fillet` says `Start` in the form that
  the stored targets have when this lands, and brings no form of its own.
- **The seam fillet's spelling.** PR 11422 asks Ev whether it becomes
  `Line::ends_at` the entry, where PATHS now has `Line::along(Start)`. So
  this unit respells the seam fillets last, in a commit of their own, and
  after the answer if it has come. The fits and the pieces are the same.
