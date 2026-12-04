# Model-compare readout 1: Opus 5.5 vs Fable 5.2

Off-file readout of `docs/MODEL-COMPARE-LOG.md` (protocol rule 11), with a
tally of the Fable-5.2-era rows of `docs/DESIGN-FORK-LOG.md`. **Not for
merge**; an orchestrator with a dispatch or a fork in flight should not
read it.

Source: main at `9f28880804` (2026-12-04): 168 model-compare rows
(PRs 6854–8187) and the design-fork rows dated 2026-11-08 on. The first
version (main at `e44e340032`, 2026-11-22, 73 rows) is commit `a9725ca6f5`
on this branch; the update re-extracted the 95 new rows and the 4 amended
ones (7041, 7054, 7146, 7185) with the same `SCHEMA.md`, and the 39 new
design-fork rows (rows with no Fable designer are marked `opus-only` and left
out of the tally).

```
docs/model-compare-log/rows/*.md
  └─ 9 extraction agents, SCHEMA.md ─→ rows.json        (168 rows; spot-checked by hand)
docs/DESIGN-FORK-LOG.md
  └─ 2 extraction agents ─→ designfork.json             (95 rows; 79 in the 5.2 era)
analyze.py ─→ results.json                              (numpy, seeded)
report.py + template.html ─→ report.html                (self-contained, theme-aware)
```

Run: `../../demos/.venv/bin/python analyze.py .` then `python3 report.py .`.

The extraction is a reading of free-form rows. Where a row did not state
a value it is null, and each agent's `notes` field says why; see
`SCHEMA.md` for what each field means and how re-reviews, sequential
second reviews and excluded halves are coded.

Severity: `severity-pilot/` is readout 1's three-unit pilot, unchanged;
`severity-11/` is the update's re-run on the eleven pairs whose reports and
blind coding are kept (its README). `report.py` reads
`severity-11/sev_results2.json`.
