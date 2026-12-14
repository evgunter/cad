---
id: the-germ-cone-section-rows-run-three-times-slower-than-on-11-22
kind: issue
title: the four germ_cone_section_rows cone rows run 1.5-3x slower than on 11-22 and left the fast set
status: open
opened: 2026-12-10
priority: P3
cost: M
refs: [fast-set-drift-12-10-the-outliers-moved-to-the-slow-set]
---

## Finding

The drift check's run 48491900934 (main `47fbdfc8`, 2026-12-10) read
four rows of `crates/sweep/tests/germ_cone_section_rows.rs` at 0.25 s
or more alone, each on the median runner:

| alone | PR-run median (range, runs) | test |
|---|---|---|
| 0.607 s | 0.887 s (0.624-1.410, 160) | `the_preview_pairs_clear_with_the_sweeps_events` (`:310`) |
| 0.462 s | 0.667 s (0.479-1.765, 163) | `an_oblique_rod_bites_one_loop_interior_to_both_faces` (`:220`) |
| 0.389 s | 0.564 s (0.409-1.657, 163) | `a_ball_across_a_generator_edge_clears_by_w4_through_the_door` |
| 0.299 s | 0.438 s (0.319-1.110, 163) | `a_parallel_pin_meets_the_cone_in_loops_cleared_on_the_pin` |

None was in the 11-22 list of fast-set tests whose PR-run p90 was
over 0.3 s. The first is therefore at least 3x slower, and the rest at
least 1.5-2.2x. The file's last content edit is `d49f9d66e8` (11-23,
landed in PR 7637), which only widened the verdicts the rows accept.
The rows read the section certificate
(`topo::test_support::section_report`, `no_event_section_report`,
`no_crossings_certificates`). Its code,
`crates/topo/src/boolean/section_cert*`, took SECTCONE's
cone-on-the-value merges in the window: PR 7354 (`4a94f7109b`,
11-22), 7395 (`f5744c8c20`, 11-23), 7637 (`59c937893a`, 11-24), 7457
(`dcc7f8041e`, 11-24) and 7725 (`3cf63557ef`, 11-24). Which of them
added the cost is unsure. GERM's sizes merges (PRs 7998, 8015, 8014,
8072) also touched it later, on 12-01 to 12-03.

## Context

GREEN's drift sitting moved these rows to the slow set (PR
`green/fast-set-drift-1210`; the readings and method are in
`work/green/fast-set-drift-12-10-the-outliers-moved-to-the-slow-set.md`). They now run nightly, and per PR only on a PR
that edits their file or spells their names. That keeps the fast gate
fast, but it means a further slowdown here is seen only by the nightly.
The baseline is the 11-22 PR-run medians in
`docs/perf-data/fast-set-times/2026-11-22-gate-p90-over-0.3.tsv`. 58
of the 90 moved rows have one, and their median grew by 1.32x since
then (`geom-core`'s by 0.97-1.00x). Only three grew by more than
1.57x. Nothing was run to produce this row: it is a reading of the
drift check's log and the history.

## What is needed

Time the row alone on a main from before the window and on today's
main (`probe.yml` with a filter on the test, at both refs). If the
gap holds, bisect the merges named above and decide whether the cost
is earned. If it is earned, close this row. If not, fix it and move
the row back to the fast set.
