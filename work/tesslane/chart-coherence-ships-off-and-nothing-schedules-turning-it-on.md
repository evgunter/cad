---
id: chart-coherence-ships-off-and-nothing-schedules-turning-it-on
kind: issue
title: the chart-coherence resident defaults Off, which answers the no-consumer row with a check nobody runs — two measurements decide whether it turns on
status: closed
opened: 2026-09-12
closed: 2026-11-21
refs: [2408]
priority: P1
cost: M
branch: tesslie/retire-coherence
---



(FIX orchestrator, 2026-09-12) Disclosed by the
`coherence-findings-have-no-consumer` lane (PR 2408) as the call it was
least sure of, and filed at the moment of disclosure per
`work/README.md` — a residue named in a PR body and nowhere else is
invisible to the re-homing sweep.

## The tension, stated fairly

`CheckId::ChartCoherence` ships with severity **`Off`**, the only
default on `ChecksConfig` that is not `Warn`. The row it answers
complained that `examine_chart_coherence` had **zero production
callers**. It now has one, wired and pinned — but out of the box
nobody runs it, and `ChecksReport::skipped` advertising the resident on
every default report is a weaker kind of reach than actually running.

**The orchestrator's judgement is that `Off` is right and the lane's
two reasons hold.** This row exists so that "right for now" does not
become a permanent silence by default.

**Reason 1 is a design property, not a preference.** The examination
has no shape door, so `Unexaminable::NonIsoCarrier` puts **two loops
per body** into `unexamined` for an ordinary trimmed cylinder — a lane
boundary, not a defect, and not actionable by the person reading it. At
`Warn` every trimmed cylinder in every document would emit two findings
meaning *"this door does not cover cones"*, which trains a reader to
ignore the check. `mesh8_corpus_coherence`'s own header states the
rule: **"A report that fires everywhere is not a report."**

**Reason 2 is a hard constraint.** This registry's per-resident cost is
MEASURED and PINNED
(`docm5_subject::the_registry_split_is_measured_at_a_pinned_point`),
and nothing has measured this resident, which reads every face of every
rest body on every run. Flipping the default would move a pinned cost
measurement on behalf of a resident nobody has measured. That is not
the baseline-preservation the discipline forbids — it is the opposite:
the pin exists to report what the registry actually costs, so the
number must be taken before the default moves, not after.

## What decides it, and it is two measurements rather than an opinion

1. **Measure this resident's cost** against the pinned point, the way
   the other two residents were measured. If it is cheap, reason 2
   dissolves.
2. **Settle whether `NonIsoCarrier` belongs in `unexamined` at all.**
   The door drops planes outright but reports non-iso carriers, and the
   2408 lane deliberately did not second-guess that taxonomy from the
   consumer side — correctly, since a consumer-side filter would be
   dropping data, which this program is against. **The honest lever is
   in the door, and the door is MESH's** (`crates/topo/src/coherence.rs`).
   If the two-loops-per-cylinder answer is a door defect rather than a
   lane boundary, reason 1 dissolves too and this is MESH's row, not
   FIX's.

Both dissolving makes the flip one field plus a set of re-baselines
(ten pins name `ChecksReport::skipped` and would stop naming this
resident). Either surviving is an answer worth writing down at the
default rather than leaving as an unexamined `Off`.

## What is NOT owed

Not a re-litigation of the resident's shape: `Advisory` (DS6's waiver
`iff`), `CheckKind::Certified`, second in `ALL`, and the
`skipped`/`unexamined` separation are all argued at their sites in
PR 2408 and pinned. This row is about one field.

## Re-homed to TESS, 2026-09-20

(FIX orchestrator) Ev, in chat, 2026-09-20: *"can you kick all the design decisions back to
the track they actually belong to, leaving fix design-free?"* FIX is the
program for rows whose fix is already written; a row whose blocking
question is a DESIGN decision belongs to the track that owns the surface
the decision is about.

**The decision this row is blocked on:** two measurements — the resident's per-run cost, and whether the examination
gets a shape door — which together decide whether `CheckId::ChartCoherence`
stops defaulting `Off`.

**Why TESS.** `crates/topo/src/coherence.rs`, the examination this resident runs, is **owned
by tess** (`work/tesslane/program.md`'s `paths`). Both measurements are about that
examination: what it costs to run over every face of every rest body, and
whether `Unexaminable::NonIsoCarrier` (two loops per ordinary trimmed cylinder)
can be narrowed by a shape door.

**The severity default itself lives on FIX's ground** —
`ChecksConfig`/`CheckId` are in `crates/editor-core/src/checks.rs`, which
territory says is owned by fix. So the flip, if it comes, is a one-line edit
here announced to FIX; what gates it is entirely TESS's to measure. The
orchestrator's standing judgement, unchanged by the move, is that `Off` is
right until both measurements exist: *"a report that fires everywhere is not a
report"*, and flipping it would move a PINNED registry cost measurement on
behalf of a resident nobody has measured.

Nothing about the finding is changed by the move: same id, same
evidence, still `open`, and no part of its question is answered for
you except where this note says Ev answered it.

## Reference note (FIX's sweep, 2026-09-21)

`coherence-findings-have-no-consumer` was dropped from this row's `refs` because the row closed with **FIX**, which left the tracker at sweep 18 — `work/fix/` is deleted and `docs/DOC-LEDGER.md` is its done-state of record. The finding is unchanged and still readable: `git show 6f0e04ce1534:work/fix/coherence-findings-have-no-consumer.md`.

## Moved to TESSLIE (the mesh answers Ok, or panics, where it should refuse or mesh right) (2026-10-28)

Cut out of TESS by its semantic-seam split (`work/README.md`, Track size) when TESS measured 146 budget points against 30. Moved by `git mv`; the id and body are unchanged.

## Ev's ruling: the examination retires (2026-11-21, PR 7224)

Ev, on PR 7224: *"nice find, sounds great!"*. That approves the recommendation both designers reached: retire `topo::examine_chart_coherence`, `CheckId::ChartCoherence`, `ImportOptions::examine_chart_coherence` and `StepImport::Solid::coherence`. The finding behind it:
- Read through the kernel's exact iso-family reading (`geom_brep::chart_iso_family`), the examination reports nothing a tier-3 body can hold beyond the ε–2ε fringe the band already counts as agreement.
- Its founding class (a carrier stated slightly off its iso curve) is real at tier 3, but an exact classifier cannot measure it: "slightly off iso" and "not iso at ε" are one fact.
- Every finding it ever made was a non-iso carrier read as iso, an off-surface carrier, or a pole-crossing arc. The mint or tier 3 refuses the last two.

The full write-up and the designers' census are in PR 7224's body; the exact-iso row it was about lived on PR 7197's branch and never reached main. PR 7197 (the door change) and PR 7224 close unmerged: the retirement supersedes them. This row closes with the unit that removes the examination.

## Closed

(2026-11-21, `tesslie/retire-coherence`.) Closed by Ev's ruling on PR 7224: the
chart-coherence examination retires rather than turning on. The
retirement PR removes `topo::examine_chart_coherence` and its report
types, `CheckId::ChartCoherence` and its `ChecksConfig::chart_coherence`
knob, `ImportOptions::examine_chart_coherence` and
`StepImport::Solid::coherence`, and their Python bindings and tags. So
there is no default left to decide.

- 2026-12-26 — moved from TESSLIE to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
