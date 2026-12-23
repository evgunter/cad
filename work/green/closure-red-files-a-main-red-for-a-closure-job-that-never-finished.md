---
id: closure-red-files-a-main-red-for-a-closure-job-that-never-finished
kind: issue
title: closure.yml's reporter files a P1 main red when the closure job lost its runner or was cancelled, because an unset other_red reads as a red step
status: closed
opened: 2026-12-17
priority: P2
cost: E
branch: green/closure-unfinished
closed: 2026-12-17
pr: 9511
---


## Finding

`.github/workflows/closure.yml`'s `report` job runs on
`needs.closure.result == 'failure'` and passes `--other-red` to
`scripts/closure-red.py` whenever `needs.closure.outputs.other_red` is not
`false`. When the closure job loses its runner, or its test step is
cancelled, the `outcome` step (`if: always()`) never runs, `other_red` is
empty, and the script files `main-red-closure-yml-is-red-after-pr-<n>-merged`
at P1 with "a step other than the test run is red; read the run", though
nothing failed.

Three of the four open closure rows on 2026-12-17 were this:
PRs 8958 (run 49222611325), 8781 (49413567890) and 9370 (49511107342).

## What is needed

An empty `other_red` means the job did not finish. Say so on the PR (re-run
it) and file nothing.
