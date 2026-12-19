---
id: a-branch-with-two-merge-bases-marks-main-only-files-as-edited
kind: issue
title: A PR branch with more than one merge base against main counts files byte-identical to main as edited, so their slow rows run on the PR
status: closed
opened: 2026-12-13
priority: P3
cost: E
closed: 2026-12-18
pr: 9587
branch: claude/project-thread-njyibt
---


Filed by UX (the UX orchestrator) from its `ux/chrome-tail` lane
(PR 9146), 2026-12-13. Not reproduced by the orchestrator; the lane's
account follows.

At head 86a1ef0848, the `test (app)` job went red on two main-owned
`crates/viewer/tests/tree_badges.rs` tests. The change filter counted
`tree_badges.rs` as "edited in this diff", although the file is
byte-identical to main's. The branch has more than one merge base
with main: it merged main and `ux/editing` twice each, and
`ux/editing` merges main as well. So the filter's diff base is not the
tree the PR is compared against. The same job passed at 7042c6d79c,
and one `rerun-failed-jobs` turned it green.

Two things to look at:
- **The filter's diff base.** "Edited in this diff" should mean what
  GitHub's PR diff shows (the merge-base tree on the PR's own base, or
  `git diff origin/main...HEAD` with one base chosen). It should not
  come from a base under which stacked lanes' merges of main show
  main's own files as changed. Every UX lane stacks on unmerged UX
  branches that merge main, so this shape is common there.
- **Two slow tests.** They took 0.349 s and 0.386 s run alone (0.24 s
  in the parallel pass), over the 0.25 s bar, so they are drift-check
  candidates.

Where to look: the change filter (`scripts/ci-filter.py`) and the
slow-set selection that reads it (`slow_set.is_edited`).

## Closed

2026-12-18, PR 9587. The new-test tokens now leave out every file whose HEAD
blob equals main's tip or one of HEAD's merge bases with main, so a file
byte-identical to main's (as `tree_badges.rs` was on PR 9146) is no longer
edited and its tests are not held to the new-test bar. The change filter's
scope (`ci-filter.py`) still reads the PR's own diff.
