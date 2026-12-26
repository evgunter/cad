---
id: a-claim-made-on-a-branch-does-not-show-on-the-board
kind: issue
title: A row claimed on a branch reads open on main until that branch merges, so a second program builds it again
status: open
opened: 2026-12-24
priority: P3
cost: E
---


A row's `status`, `branch` and `pr` are true of the tree they are read in. A
program that claims a row in the unit's own branch leaves it `open` on main,
which is what the board and every other orchestrator read.

**What it cost, 2026-12-24.** BOXFINISH had
`two-meetings-the-ends-find-at-one-root-are-taken-for-both-roots` (P0, CPAIR's)
in its last review, as PR 10287, with the claim on that branch alone. Main said
`open`, so CPAIR dispatched it, and a lane built a second cure of the same two
functions (PR 10529) before 10287 merged.

`work.py incoming` cannot tell: it lists what main has and a branch lacks, and
this is the reverse.

**What would tell**, in either form:

- a claim goes to main at once, in a PR of its own that holds only the row's
  header. It is a rule, and depends on being followed;
- a check before a dispatch that asks the open PRs which of them touch the
  row's file. It needs no one's discipline. By hand, for one row:

```sh
for p in 1 2 3; do gh api "repos/evgunter/cad/pulls?state=open&per_page=100&page=$p" --jq '.[].number'; done |
  xargs -P 8 -I{} sh -c 'gh api "repos/evgunter/cad/pulls/{}/files?per_page=100" --jq ".[].filename" | grep -q "<row id>" && echo {}'
```

  It took under a minute over 161 open PRs. It reads the first 100 files of
  each, so a large PR needs its later pages too.

**Closes when** an orchestrator who is about to dispatch a row is told of an open
PR that already claims it.
