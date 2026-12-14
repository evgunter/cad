# Measure: three rows reopened by the torus carrier (PR 8652), close or re-scope them

Rows, all in `work/embedchart/`. Each carries a "2026-12-13: the torus carrier landed" section from EMBED; read it.
- A: `a-cell-a-few-ulps-short-of-a-shared-edges-line-reads-its-end-with-no-zero.md`. Its witness is embedded on bare main without the carrier. Does any body still reach the finding?
- B: `a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner.md`. The coaxial seam now embeds at Interval except at ε=1e-12. Is the 1e-12 residue this row's finding, or another row's?
- C: `a-square-run-is-signed-as-built-but-refuses-turned-moved-or-mirrored.md`. The bar less the ring now embeds in all 5 poses at both scalars. Is anything of the finding left?

Discipline: `briefs/trace-then-fix-common.md`, measure-only. No production code changes unless a row turns out to have a live false certificate (then stop and report).

## Per row
1. Re-run its witnesses on current main, through the census door if useful, and report what refuses and at which exit.
2. Trace the remaining refusals, if any, to the reading the row names. Confirm the finding is still live or refute it.
   - If the reading named is now unreachable, look for a body that still reaches it (BY-INSPECTION is acceptable, with file:line).
   - If none exists, close the row with the evidence.
   - If it is live, re-title it to its residue, re-band it, and give a witness.
   - For B's 1e-12 residue: check whether `corner_cut`'s enclosure decision (38502a0886) or the walk's ε is the cause, and whose row it belongs on.
3. One tracker-only PR against main: rows closed or re-scoped, and a log line on `work/embedchart/log.md`. Lint must pass.

Branch `embedchart/after-torus-carrier`. Report the PR number and head via send_message to "@parent". Don't merge.
