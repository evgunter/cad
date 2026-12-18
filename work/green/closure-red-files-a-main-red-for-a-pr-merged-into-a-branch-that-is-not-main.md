---
id: closure-red-files-a-main-red-for-a-pr-merged-into-a-branch-that-is-not-main
kind: issue
title: closure.yml's reporter files a P1 main red for a PR merged into a branch that is not main, because it reads .merged and not the base
status: closed
opened: 2026-12-18
priority: P2
cost: E
closed: 2026-12-18
---



Found by GREEN's lane A, round 2 (`green/closure-9545`), closing
`main-red-closure-yml-is-red-after-pr-9545-merged`.

## Measured

`scripts/closure-red.py`'s `main` (`scripts/closure-red.py:183`) asks
GitHub only whether the PR merged (`.merged`), and `case` then reads a
merged red as a red on main and files a P1 on GREEN's slate. It never
reads the PR's base. Three of the eight `main-red-closure-yml-is-red-after-pr-*-merged`
rows on this slate came from PRs merged into `embedgate/gate`, EMBEDGATE's
staging branch, not main: 8781, 9370 and 9545. 8781 and 9370 were closed
for another reason (the job never finished); 9545's eight reds are the
gate branch's own refusals, already listed on that branch's landing census
(`work/embedgate/the-at-rest-gate-certifies-embedding.md` there), and none
is red on main.

Its check for a known red reads `origin/main`'s `work/` (`verdict`, after
`git checkout --detach origin/main`), so a red named only on the staging
branch's own rows is never found known either.

## Fix

Read the base with the merge (`.merged` and `.base.ref`), and treat a PR
merged into any branch but main as not merged for filing: it still gets
its comment on the PR, and nothing is filed on main. A selftest row for
the case: a merged PR whose base is not main files nothing.

## Closed (2026-12-18): the reporter reads the base

Closed by GREEN's lane A (PR 9575). `scripts/closure-red.py` now reads
`.merged` and `.base.ref` together, and `case` returns `off_main` for a PR
merged into any branch but main: it comments on the PR that the red is that
branch's, and files nothing. The selftest covers a merged PR into
`embedgate/gate` with failing rows, with another red step and unfinished.
