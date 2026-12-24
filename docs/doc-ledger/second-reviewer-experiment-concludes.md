# The second-reviewer experiment concludes — 2026-12-22

What a second reviewer buys beside a Fable 5.2 one on a dual-tier unit,
and whether it matters that the second is Opus 5.5 or another Fable 5.2
(opened 2026-12-04), was concluded by Ev on 2026-12-22, on readout 1.
Dual-tier units keep two reviewers, one Opus and one Fable, and are
measured from then on by the reviewer comparison (since concluded,
`docs/doc-ledger/reviewer-compare-experiment-concludes.md`). Its protocol
(`docs/SECOND-REVIEWER-PROTOCOL.md`), its log of dated entries
(`docs/SECOND-REVIEWER-LOG.md`) and its rows
(`docs/second-reviewer-log/rows/`, one file per unit) are deleted.

**Recovery:** `git show 71ca8ca7bf6:docs/SECOND-REVIEWER-PROTOCOL.md`,
and the same for the log and any row (the last commit on main that
touched them). The readout was never on main; it is on
`analysis/second-reviewer/readout-1`, and each unit's draws and kept
reports are on the other branches under `analysis/second-reviewer/`.

Every row is Opus 5.5 and Fable 5.2; none has an Opus 5.6 agent. Its
rows are not pooled with the reviewer comparison's.

A unit whose reviews were already dispatched under it finishes them as
drawn and records no row in either experiment; an open PR that carries
a row file drops it. A dual-tier unit whose reviews are not yet
dispatched, drawn or not, goes to the reviewer comparison.
