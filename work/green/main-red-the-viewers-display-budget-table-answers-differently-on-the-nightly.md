---
id: main-red-the-viewers-display-budget-table-answers-differently-on-the-nightly
kind: issue
title: Main red (nightly viewer job): display_budget's the_budget_commits_the_delta_it_always_has reads a moved budget table on 12-17 and 12-18
status: closed
opened: 2026-12-18
priority: P2
cost: E
closed: 2026-12-23
pr: 9987
branch: ux/display-budget-table
---


Found by the GREEN orchestrator reading the nightly's `viewer app feature (eframe + wgpu)` job: red on 2026-12-17 (run 49983283351) and 2026-12-18 (run 50231795263, job 154923965137, main 3482a6daae), 1 of 2202 tests:

`viewer::all display_budget::the_budget_commits_the_delta_it_always_has` (`crates/viewer/tests/display_budget.rs:1103`) panics at `:1152`: "the budget answers differently than it did", printing the table it reads now (for example `die` at requested 1e-4: largest_probe 348, probe_triangles 1044, stop Flat).

No row held it; CHROME's P4 `the-starting-delta-has-one-home-and-five-prose-spellings` only names the test. Next: diff the printed table against the pinned one, bisect the merge between 12-16 and 12-17, and re-bless with that merge's reason or pin and file on its owner.

## Taken, and traced (2026-12-23)

Taken by the UX program's lane on `ux/display-budget-table`.

- **The window above is wrong.** The nightly of 12-15 (main `659e1a5898`) is green on this test and the one of 12-16 (`065417abc3`) is red, with the table that main still prints.
- **The merge is PR 9335's** (`3bb4a9d8f`, the one division of the turn): its first parent passes this test, and it prints main's table to the last digit.
- **The move is right.** A pip's ball face shares a rim with its fillet, and the two now divide the turn once, at the finer count of the two. Ev approved that rule on PR 9335. That PR did not run this test, which is in the slow set.
- The table is re-blessed on that branch. What the rule costs a die is `a-ball-beside-its-fillet-takes-the-fillets-count-on-every-column`.

## Closed (2026-12-23)

PR 9987. The table takes the answers of PR 9335's rule, which Ev approved. What that rule costs a die is `a-ball-beside-its-fillet-takes-the-fillets-count-on-every-column`.
