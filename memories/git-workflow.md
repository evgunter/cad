---
name: git-workflow
description: The GitHub hazards around this repo's merge-only workflow — stacked branches, unprotected main
metadata:
  type: feedback
---

The workflow is in `CLAUDE.md` ("Git workflow", and "The GitHub surface"
for what must not be published). What it leaves out:

- **Push after each meaningful commit**, before review. Ev follows work
  in progress on GitHub.
- **Never delete a branch that another PR is stacked on.** GitHub closes
  the stacked PR, and it can never be reopened. Retarget it to main
  first, or keep the branch.
- **main has no branch protection**, so `gh pr merge --auto` merges at
  once. Check the runs yourself (`docs/prompts/ci-and-merging.md`).
