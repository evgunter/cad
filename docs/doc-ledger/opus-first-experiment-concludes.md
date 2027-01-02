# The Opus-first dual review concludes — 2027-01-02

What the second reviewer of a dual-tier unit buys when the first is the
current Opus, and whether it matters that the second is a Fable or
another Opus (opened 2026-12-24), was concluded by Ev on 2027-01-02, on
readout 1 (PR 12461). The second reviewer is an Opus from now on; the
draws, the blind comparison of a unit's two reports and the rows end; and
a hard unit always gets both reviews. How such a unit is reviewed is in `memories/orchestration-model.md`. Its
protocol (`docs/OPUS-FIRST-PROTOCOL.md`), its log of dated entries
(`docs/OPUS-FIRST-LOG.md`) and its rows (`docs/opus-first-log/rows/`,
one file per unit) are deleted.

**Recovery:** `git show dead732a8c1:docs/OPUS-FIRST-PROTOCOL.md`, and the same
for the log and any row (a commit on main from just before they were
deleted). The readout was never on main; it is on
`analysis/opus-first/readout-1`, and each unit's draws and kept reports
are on the other branches under `analysis/opus-first/`.

Its one era is Opus 5.6 and Fable 5.2.

A unit whose first review was already dispatched under it finishes as
drawn and records no row; an open PR that carries a row file drops it. A
dual-tier unit with no review dispatched yet, drawn or not, gets two Opus
reviewers. The log's list of defects that a single review let
through ends with it: such a defect is a row on the tracker, as any other.
