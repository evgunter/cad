# The reviewer comparison concludes — 2026-12-24

How the current Opus and the current Fable compare as reviewers
(opened 2026-12-22) was concluded by Ev on 2026-12-24, in chat, on a
quick look at its rows and not on a full readout. Single reviews run on
the current Opus from now on (`memories/orchestration-model.md`), and
the dual tier's second reviewer is measured by a new experiment
(since concluded,
`docs/doc-ledger/opus-first-experiment-concludes.md`). Its protocol
(`docs/REVIEWER-COMPARE-PROTOCOL.md`), its log of dated entries
(`docs/REVIEWER-COMPARE-LOG.md`) and its rows
(`docs/reviewer-compare-log/rows/`, one file per unit) are deleted.

**Recovery:** `git show 797954be5c8:docs/REVIEWER-COMPARE-PROTOCOL.md`,
and the same for the log and any row (the last commit on main that
touched them). There is no readout. Each unit's draws and kept reports
are on the branches under `analysis/reviewer-compare/`.

Its one era is Opus 5.6 and Fable 5.2. Its rows are not pooled with the
new experiment's.

A unit whose reviews were already dispatched under it finishes them as
drawn and records no row in either experiment; an open PR that carries
a row file drops it. A unit whose reviews are not yet dispatched, drawn
or not, follows the new rules: a single review runs on Opus, and a
dual-tier unit takes a new draw.
