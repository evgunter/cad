# Second reviewer — experiment log

**This is process data (an experiment log), not a design
reference** — nothing here binds kernel design; it moves out of
`docs/` when the experiment concludes.

Standing experiment (Ev, in-chat, 2026-12-04). **The protocol in
force lives in `docs/SECOND-REVIEWER-PROTOCOL.md`.** Each row is one
file, `docs/second-reviewer-log/rows/PR-<n>.md`, naming the protocol
it was recorded under by commit hash, so `git show
<hash>:docs/SECOND-REVIEWER-PROTOCOL.md` reads that version. This
file holds the dated entries: opening, instrument notes, protocol
changes, readouts' rulings and the close.

## Entries

- **Opened (Ev, in-chat, 2026-12-04, on model-comparison readout
  1).** What a second reviewer buys beside a Fable 5.2 reviewer on a
  dual-tier unit, and whether it matters that the second is Opus 5.5
  or another Fable 5.2. It opens as the model comparison concludes
  (`docs/doc-ledger/model-compare-experiment-concludes.md`) and is a
  new experiment, not a continuation of it (Ev, PR 8216): its rows
  are not pooled with the model comparison's, though a readout may
  show that experiment's Opus + Fable pairs beside these, apart.
  Every agent at opening is Opus 5.5 or Fable 5.2; the rows record
  the version each agent actually ran (protocol rule 4).
- **Instrument note (Ev, in-chat, 2026-12-22): OPUS 5.6 RELEASE
  BOUNDARY.** Opus 5.6 was released by 2026-12-22. Every row on main
  when this note was written (to PR 9749) names Opus 5.5 and none
  names Opus 5.6. The release changes the FO arm's second reviewer, and
  the implementer, fix pass and orchestrator in both arms. An analysis
  of this log must keep rows whose Opus agents are 5.6 SEPARATE from
  the Opus 5.5 rows, report the eras apart, and say so; it reads each
  agent's version from the row, not from the date. A unit with an
  agent on each side of the release (or one agent that ran across it)
  SPANS it and joins neither era. The protocol's "Opus 5.5" names the
  model at opening. The Opus 5.6 vs Fable 5.2 reviewer question on
  single-review units is a separate experiment,
  `docs/REVIEWER-COMPARE-PROTOCOL.md`.
- **Protocol change (Ev, in-chat, 2026-12-22): the implementer runs on
  Opus, with no version named** (rule 2), so a release no longer makes
  the rule stale. Rows still record the exact version (rule 4), and
  the release boundary above still splits them.
