# Opus-first dual review — experiment log

**This is process data (an experiment log), not a design
reference** — nothing here binds kernel design; it moves out of
`docs/` when the experiment concludes.

Standing experiment (Ev, in-chat, 2026-12-24). **The protocol in
force lives in `docs/OPUS-FIRST-PROTOCOL.md`.** Each row is one file,
`docs/opus-first-log/rows/PR-<n>.md`, naming the protocol its unit was
drawn under by commit hash, so `git show
<hash>:docs/OPUS-FIRST-PROTOCOL.md` reads that version. This file
holds the dated entries: opening, instrument notes, protocol changes,
readouts' rulings and the close.

## Entries

- **Opened (Ev, in-chat, 2026-12-24).** A dual-tier unit's first
  reviewer is Opus, and a draw makes the second a Fable (OF) or another
  Opus (OO). It is a new experiment, not a continuation of the reviewer
  comparison: its question and its draw differ, and no row there is
  pooled with these. The opening era is Opus 5.6 and Fable 5.2.

## Later escapes, single reviews

Rule 10's lines for single-reviewed units.

- **2026-12-25, PR 10933** (SCALAR, M). It left two readers of what it
  changed behind, and both were red on main within the day: a slow row
  that counts the margins one decision keeps
  (`a_dropped_first_reading_leaves_no_decision_at_sym`, mended by PR
  11004), and `tools/k-lint`'s roster, which looked for a wrapper that it
  took out (mended by PR 11015). The review raised neither. It had listed
  the slow rows as not run, and did not name the tools outside the
  workspace.
- **2026-12-25, PR 10920** (SCALAR, M). It added `topo::Mass` and two sums
  of `MassProperties` to the façade and left `pncad-py`'s binding census
  (`crates/pncad-py/tests/test_binding_census.py`) red, two tests of
  fourteen, until PR 11033. The review did not raise it; it listed the
  Python suite as not run. Another program saw it within the hour.
