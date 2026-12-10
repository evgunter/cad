---
id: coincidence-zone-priced-budget-at-the-floor
kind: issue
title: The coincidence zone of a magnitude slot refuses DegenerateExtrusion on every sub-box yet is bisected to the depth floor and priced Budget
status: closed
opened: 2026-09-05
refs: [a-node-that-fails-definitely-over-a-leaf-bisects-to-the-budget, 7700, 8455]
priority: P1
cost: C
closed: 2026-12-09
---

## What

On the planted-flip fixture `slab(20ε, 40ε)`
(`crates/editor-core/tests/m10_3_driver_interval.rs`), a leaf whose
depth enclosure sits wholly inside the coincidence zone `(−ε, ε)`
decides `extrusion_normal_component` as `Zero` DEFINITELY and the
extrude refuses `ExtrudeError::DegenerateExtrusion`
(`crates/sweep/src/extrude.rs`) — a definite refusal, not an
escalation. Every sub-box of such a leaf refuses identically, yet
`drive::classify_replay` (`crates/editor-core/src/drive.rs`) has no
arm for it: the failure is neither an escalation nor one of the
`box_independent_measure_class` kinds, so the leaf bisects to the
depth floor and is priced `Budget`.

Measured (R2's leaf ledger on PR #1969's head, 4096 leaves): `Budget`
mass **2.499 %** lies wholly in `[−ε, ε]` and **0.011 %** within
`0.01ε` of the band's four edges; no `Budget` mass anywhere else.
`SliverTerminal` is 22.498 %, all of it wholly inside `(ε, Kε)` or
`(−Kε, −ε)`, naming `extrusion_normal_component`. The k-stats row
`a_sliver_wrapped_in_the_ops_own_error_is_priced_sliver_terminal_not_budget`
bounds the `Budget` mass by `2ε / 80ε + 1e-3` rather than claiming it.

## Why it is M10's

It is the same class M10-6 recognised for measure refusals
(`box_independent_measure_class`, retired in PR 6292 with the
`min_clearance` measure that was its only member: a fact about the document no box
moves, priced under its own name rather than refined to the floor),
but the refusal is a KERNEL one — a magnitude slot decided zero — and
naming it is a driver decision: a `RefusalReason` for "the box lies in
a coincidence zone of a magnitude slot", terminal like a sliver, with
the degenerate-extrusion (and its siblings: a zero revolve angle, a
zero pattern step) mapped to it.

## Re-homed at M10's exit sweep (2026-09-13)

Here because the fix is a `RefusalReason` arm in `drive::classify_replay`, and
`crates/editor-core/src/drive.rs` is PROPS' at this sweep — the analysis lane its
`keep_out` said it would inherit here. The row already `refs` PROPS' own
`k-stats-escalation-channel-and-redo`.

From `work/m10/` at M10's close (`docs/DOC-LEDGER.md` sweep 13; the walk and the directory are recoverable at the SHA it names). The id is unchanged.

## What it costs a consumer (DOCM-9, 2026-09-13)

Evidence added here rather than in a second row: the defect is the
one above, and this is what it makes unreportable one level up.

`classify_replay`'s catch-all — `_ => return LeafVerdict::Bisect` for a
node that FAILED for anything but an escalation, a guided structure
flip, or a box-independent measure refusal — means a leaf where a node
definitely does not build never reaches the verdict comparison. So a
`FlipCrossing` can carry a node STANDING change by exactly one route,
`NodeErrorKind::ProfileLaneReplay { structure: Some(Flipped), .. }`
(plus the descendants that route poisons). Every other way for a
document to stop building over part of a box — a degenerate extrusion,
a profile the loops of which stop being simple, a boolean that empties
— is priced `Budget` instead.

`editor_core::range` (DOCM-9) reads a drive's leaves as a range and
reports a boundary under the class of the first leaf the driver
classified definitely otherwise. Its `NewFailure` arm — "a node that
built at the witness does not, inside this bracket", which is the
answer `viewer::bounds` exists to give — is therefore unreachable on
every fixture the unit could build: the boundary comes back
`DecisionFlip` where the far side still builds, and `Indeterminate`
(`Budget`) where it does not. `crates/editor-core/tests/docm9_range.rs`
covers the three reachable arms and states this gap; the arm stays in
the contract because the driver naming these refusals terminally is
what makes it reachable, and a vocabulary that grew the arm later
would silently reclassify existing reports.

Measured on the query's own fixtures at `d2c084d18`: a plate whose
circular hole slides out of it (`round_escape`, a 10x2 plate, a
0.2-radius hole, seed `[-1, 5.5]`, 256 leaves) reports `DecisionFlip`
at offset 3.367 and never reaches the containment inversion beyond
10.2; a 2x2 plate with a square hole whose centre is a parameter
certifies NOTHING at any seed down to `±1e-7` (that second observation
is its own row, `parametric-polygon-loop-certifies-nothing`).

## The tangency certificate's definite refusals join the class (PR 3343, 2026-09-28)

This is a second kernel refusal in the class. `geom_brep::certify`'s
tangent arm refuses definitely in two ways: `ResidualExceeded {
TangentParallel }` when a definite parallelism defect at the folded
arm renames a second-order refusal, and `NotSecondOrderSeparated`
when the second-order margin is a definite `Zero`. The escalation log
now carries nothing for either (`k_stats::splice_superseded`). On the
sliver-shaped box of `m5_pr9_tangent`'s
`a_renamed_refusal_leaves_no_second_order_escalation_on_the_log` (a
cylinder `R = 1.6·Kε`, sagitta `0.8·Kε`), such a node therefore reaches
`classify_replay`'s `_ => Bisect` and is priced `Budget` at the floor.
Before PR 3343 it was a terminal `SliverTerminal` under a cause the
node did not refuse for. For `NotSecondOrderSeparated` the refusal is
stable on every sub-box. For the renamed refusal no sub-box certifies
whenever K > 2 and neither surface is a fat torus (the argument is at
the arm). The terminal name this row asks for would cover both.

## A negative depth joins the class, as a half-line (RECIPE, 2026-10-02)

An extrude's distance is a depth now (Ev, #3551;
`work/recipe/extrude-distance-is-a-depth-and-a-side.md`): the door
refuses a definitely negative one, `ExtrudeError::NegativeDepth`, through
the same `extrusion_normal_component` decision. That refusal is stable on
every sub-box, so it reaches `classify_replay`'s `_ => Bisect` like the
zero zone, but its zone is the whole half-line below zero rather than a
band of width `2ε`. A range seed that reaches far below zero now spends
its whole leaf budget there.

Measured on `docm9_range`'s slab (a unit square extruded by the
parameter `depth`, nominal 1.0, seed `[-1.05, 0.5]`, `budget(24, 2048)`):
the low side, a `DecisionFlip` while a negative depth built, is now
`Indeterminate { certified_to: -0.99995…, reason: Budget(Leaves {
max_leaves: 2048 }) }`. A seed crossing zero by `2⁻²⁰` instead reaches
the driver's floor at the crossing
(`viewer/tests/docm9_range_vs_probe.rs`'s `SEED_LO`). The suite's
`DecisionFlip` fixture moved to a profile vertex passing through
collinear, whose far side builds. The terminal name this row asks for
would cover the half-line too.

## A reference that outlived its program (2026-10-03)

`k-stats-escalation-channel-and-redo` was PROPS' and was deleted with `work/props/` when that program closed.
It is dropped from this row's `refs:` because `refs` names live items; the
finding is unchanged and readable at `git show 63df2069c:work/props/<id>.md`,
and PROPS' done-state of record is `docs/doc-ledger/props-leaves-the-tracker.md`.

## The half-line is gone: a negative depth builds (DOCTAIL, 2026-11-18)

(DOCTAIL, `work/doctail/a-face-frame-and-a-signed-extrude-for-a-sketch-on-a-face.md`) The section "A negative depth joins the class, as a half-line" no longer holds. An extrude's depth is signed (DESIGN.md `[placement]`, Ev's ruling on `[ev]` #7073): on the sweep's own `NegativeDepth` verdict `wire_extrude` sweeps `|d|` and lifts the body `d` along the profile's `z`, so a definitely negative depth builds a pocket's tool and never reaches `classify_replay`. What stays in the class from the extrude is the zero zone `(−ε, ε)`, `DegenerateExtrusion`, as first written above. `m10_3_driver_interval`'s `a_sliver_wrapped_in_the_ops_own_error_is_priced_sliver_terminal_not_budget` is back to bounding the `Budget` mass by `2ε / 80ε + 1e-3`. A range seed far below zero no longer spends its leaves there; the viewer's sampling probe, which steps over a point floor, is its own row (`work/viewer/`'s, filed in the same PR).

## Closed (VERDICT triage, 2026-12-09)

Still true on main, and now BOXFINISH's:
`work/boxfinish/a-node-that-fails-definitely-over-a-leaf-bisects-to-the-budget.md`
measured the same class (27,667 leaves, all `DegenerateExtrusion` in
the zero band). Ev ruled on `[ev]` PR 7700 (merged 2026-12-05) that a
node failing on a decided answer where the witness builds is a
`FlipCrossing` naming the turned decision, refused at once — not the
new terminal `RefusalReason` this row proposed. That is being built on
PR 8455 (`boxfinish/parted-gate`). This row's measurements were carried
onto BOXFINISH's row.
