# Second-reviewer readout 1

Off-file readout (protocol rule 11). **Not for merge**; an orchestrator
with a dispatch in flight should not read it. Source: the 72 rows of
`docs/second-reviewer-log/rows/` on main at `4dee0a21d` (2026-12-22),
all Opus 5.5 / Fable 5.2.

Six extraction agents under `SCHEMA.md` -> `rows.json`;
`python3 analyze.py .` -> `results.json`; `python3 report.py` (run
here) -> `report.html`. Needs numpy; seeded.
