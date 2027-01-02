---
id: two-of-merge-faces-spline-rows-are-over-the-fast-sets-second
kind: issue
title: Two tests of merge_faces::spline_rows cost 4.0 s and 1.9 s in the fast set, so every PR that runs topo's tests is red on its time check
status: open
opened: 2026-12-26
priority: P1
cost: E
---

`crates/topo/src/merge_faces_spline_rows.rs:1285` and `:1356`:
`a_classs_runs_merge_together_whichever_is_first` costs 4.0 s run alone, and
`two_classes_that_withhold_edges_are_each_staged_alone` 1.9 s. The bar for any
fast-set test is 1.0 s (`scripts/check-fast-set-times.py`), so the hosted
`test (kernel)` job is red on them for every PR that runs topo's tests, with
all of its 14,794 tests passing. Seen on
https://github.com/evgunter/cad/pull/11357, which touches neither. They came
with https://github.com/evgunter/cad/pull/10732.

Make them faster, or move them to the slow set in `.config/nextest.toml`,
beside the other `merge_faces` rows.

A third since then, on `d1d7d68299b`: `spline_region::rows::a_loop_open_in_the_chart_by_the_most_a_joint_closes_reads_as_closed`, 1.3 s.
