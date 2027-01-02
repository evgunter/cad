---
id: the-four-fillet-verbs-and-their-arrival-states-retire
kind: unit
title: The four fillet verbs and their arrival states retire, and every caller writes the one verb
status: dispatched
opened: 2026-12-26
priority: P1
cost: H
parent: the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to
branch: repeat/retire-old-fillets
---

A cut of `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`. It follows PR 11378, which is on main.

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
- **What kept the working name out of a document goes** (PR 11378):
  `Verb::is_offered` and its readers, and `NoStepForVerb`. The step gets
  its place in the document, the viewer and Python.
- **The outlines that a fillet's corner moves**: 12 in `profile`'s tests,
  one in the viewer's, `docs/GUIDE.md`'s two arc examples, the tour's
  rocker and the Python north star. PR 11378's body lists them. Each
  takes the spelling that
  `which-crossing-a-fillet-rounds-where-its-sides-meet-twice` decides, and
  a test holds where the fillet ends and not only the vertex count.
- **One `Bearing` and one `Pose`**: this unit's and `arc_onto`'s
  (PR 11501) are the same types. Keep `arc_onto`'s. Look again then at
  whether an arrival needs its typed, stored and form spellings all three.

- **First, what the last review of PR 11378 left** (APPROVE-WITH-FIXES, at
  `d7256eede`; nobody can write the verb until this unit lands):
  - A refusal that `Arc::via`'s `q` causes names `q`, in its words, its
    numbers and its advice. Today it speaks of the arrival side's anchor.
  - A radius that a refusal names builds, or the refusal does not promise
    it: `via` computes it without `q`, and 64 of 1,706 other refusals were
    refused again at the radius they had named. `crates/profile/README.md`
    ("the fillet it names builds past this gate") says what is true.
  - Tests for the surviving mutants: `q` exactly at the trim; the end at
    the trim with `q` short of it; the directions that `fillet`'s joints are
    told (the run in against a bound bearing, and `construct_last` at the
    arc's far end), by running a path's courses end to end.
  - The public bounds `Straight` and `Curved` are exported beside `Rounds`.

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
- **The seam fillet** is `Line::ends_at` the entry with the arrival mark
  (`StartArrivesTangent`), and `Line::along` never closes (Ev, PR 11422).
  Every seam fillet is respelled so.
- **`Start` in the document.** SELFREF replaces the stored `Start` target
  by a read of the entry
  (`work/selfref/a-profile-program-refers-to-its-entry-and-its-own-copy.md`).
  Until that lands, the stored `fillet` says `Start` in the form that the
  other stored targets have, and brings no form of its own.
