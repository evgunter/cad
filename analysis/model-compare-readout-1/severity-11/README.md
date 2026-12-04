# Severity re-grading, eleven pairs (2026-12-04)

Readout 1's question (Ev, 2026-11-22): how much of Fable 5.2's MAJOR excess as
a reviewer is grading harder, or raising things Opus would not think worth
fixing, rather than finding more? `../severity-pilot/` answered it on three
pairs; this repeats it on every concurrent pair whose two full reports and
blind correspondence coding are kept on an analysis branch.

## Material

| unit dir | PR | source | A / B |
|---|---|---|---|
| `u6972`, `box-region`, `anchored-conic` | 6972, 7225, 7203 | readout 1's pilot | as in `../severity-pilot/` |
| `u7394` | 7394 | `analysis/model-compare/boxfinish-2026-11-14` | Fable / Opus |
| `u7488`, `u7492`, `u7686`, `u7712`, `u7723` | 7488, 7492, 7686, 7712, 7723 | same | Opus / Fable |
| `u7850` | 7850 | same | Fable / Opus |
| `certdec` | 7615 | `analysis/model-compare/tesslane-2026-11-14`, `tesslane-notes/certdec-*` (R1 = Fable in two parts, R2 = Opus) | Fable / Opus |

A/B mappings are from each ledger's blind-coding draw. 387 underlying defects:
154 Fable only, 67 Opus only, 166 both. All eleven units are H.

## Method

1. One agent per new unit (`NEUTRALIZE.md`) rewrote every defect of the coding
   into one template (claim, where, evidence, consequence) with severity,
   confidence and attribution stripped, and wrote the coding's A/B source and
   labels separately to `key_items.json`. The three pilot units reuse their
   pilot `neutral.json`.
2. `key2.py` maps A/B to models → `key2.json`.
3. `build_packets2.py` gives each defect an opaque id, splits the units into two
   groups, and gives each of four raters per group its own shuffle.
4. Eight blind raters (`RATE.md`): per group two Opus and two Fable
   (`rater_models.json`). Each graded MAJOR/MINOR/NOTE/STYLE, said act yes/no,
   and ranked each unit's findings.
5. `sev_analyze2.py` unblinds → `sev_results2.json`. Intervals: a two-stage
   bootstrap (units, then findings within unit); tests: within-unit permutation.

Run: `python3 -I sev_analyze2.py .`

## Result

| | Fable only | both | Opus only |
|---|---|---|---|
| n | 154 | 166 | 67 |
| blind grade, mean (MAJOR 3 … STYLE 0) | 1.54 | 1.74 | 1.37 |
| mean rank percentile (0 most severe) | 0.53 | 0.43 | 0.61 |
| in their unit's bottom third | 34% | 25% | 43% |
| blind-consensus MAJORs | 12 | 27 | 4 |
| raters would ask the author to act | 67% | 71% | 55% |

- **No long tail of Fable-only findings.** They sit in the bottom third at the
  chance rate; Opus-only findings do so more often. Fable-only minus Opus-only:
  grade +0.17 [−0.04, +0.39] (permutation p = 0.13), rank percentile −0.08
  [−0.15, −0.01] (p = 0.04).
- **Shared findings grade highest**: unilateral findings from either side are
  milder, as expected when the obvious defects are found twice.
- **Both reviewers label about half a grade below the blind consensus, alike**
  (Fable −0.49, Opus −0.45). On 134 shared findings both labelled: Fable higher
  in 23, Opus higher in 23, same in 88. Of the MAJOR labels, 17 of Fable's 26
  and 10 of Opus's 12 are blind MAJORs.
- **The raters agree** (Spearman 0.85 / 0.94 / 0.97 on ranks; all four within
  one grade on 99% of findings), and Fable and Opus raters grade the three
  groups alike to within 0.05.

This withdraws the pilot's "Opus is the more lenient grader": with eleven
units the two grade alike.

Limits: one neutralizer per unit (a subagent on this session's model, Opus
5.5); the raters assume each finding's facts are true; all units H; PR 7712's
Fable review was cut by an outage and resumed, which takes the pair out of the
paired tally but not out of this severity question.
