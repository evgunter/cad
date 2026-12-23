---
id: main-red-the-viewers-display-budget-table-answers-differently-on-the-nightly
kind: issue
title: Main red (nightly viewer job): display_budget's the_budget_commits_the_delta_it_always_has reads a moved budget table on 12-17 and 12-18
status: open
opened: 2026-12-18
priority: P2
cost: E
---


Found by the GREEN orchestrator reading the nightly's `viewer app feature (eframe + wgpu)` job: red on 2026-12-17 (run 49983283351) and 2026-12-18 (run 50231795263, job 154923965137, main 3482a6daae), 1 of 2202 tests:

`viewer::all display_budget::the_budget_commits_the_delta_it_always_has` (`crates/viewer/tests/display_budget.rs:1103`) panics at `:1152`: "the budget answers differently than it did", printing the table it reads now (for example `die` at requested 1e-4: largest_probe 348, probe_triangles 1044, stop Flat).

No row held it; CHROME's P4 `the-starting-delta-has-one-home-and-five-prose-spellings` only names the test. Next: diff the printed table against the pinned one, bisect the merge between 12-16 and 12-17, and re-bless with that merge's reason or pin and file on its owner.
