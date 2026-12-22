# The model comparison concludes — 2026-12-04

The Opus 5.5 vs Fable 5.2 comparison of implementers and reviewers
(opened 2026-11-10) was concluded by Ev on 2026-12-04, on readout 1.
The models it settled are standing assignments in
`memories/orchestration-model.md`: implementers and their fix passes
run on Opus 5.5, and a review on Fable 5.2 unless its tier says
otherwise. Its protocol (`docs/MODEL-COMPARE-PROTOCOL.md`), its log of
dated entries (`docs/MODEL-COMPARE-LOG.md`) and its rows
(`docs/model-compare-log/rows/`, one file per unit) are deleted.

**Recovery:** `git show d633e813ce6:docs/MODEL-COMPARE-LOG.md`, and the
same for the protocol and any row (the last commit on main that
touched them). Its readouts were never on main; they are on branches
under `analysis/model-compare/`, along with each unit's draws.

A unit dispatched under it whose row was not yet recorded records
none: both questions are closed. Its dual-tier question carries on as
a new experiment (since concluded,
`docs/doc-ledger/second-reviewer-experiment-concludes.md`), which reuses its
blinding, recording and fair-row rules; their rows are not pooled.
