---
id: a-main-merge-into-an-integration-branch-reruns-nearly-every-test-alone-against-the-new-test-bar
kind: issue
title: A PR that merges main into an integration branch counts every file main changed as edited, so its kernel job re-runs nearly every test alone against the 0.25 s bar for hours
status: open
opened: 2026-12-18
priority: P0
cost: E
---

Filed by EMBEDGATE's orchestrator (2026-12-18) at Ev's request, from PR 9561
(`embedgate/main-into-gate-1217` → `embedgate/gate`: main merged into an
integration branch), kernel job 154816090219 on 045fe86907.

## Measured

- The change filter's base is the PR's base branch (`embedgate/gate`), so
  "this diff" is every change main made since the gate last took it.
  That is 1001 files, and `--new-since` printed **36322 tokens**
  (`.github/workflows/ci.yml:451`). The same job on PR 9553, an
  ordinary gate PR, printed 701.
- So nearly every test reads as added or edited and faces the 0.25 s BAR
  instead of the 1.0 s CEILING (`scripts/check-fast-set-times.py:17-18`,
  `bar()` at :242). The default-ε step's report: "15167 passing tests
  timed; **703** read at or over their bar times 0.75 in the parallel
  pass … and were re-run alone (up to 3 passes) in **4800.7 s** … 446 cost
  their bar or more".
- The job ran 01:13Z–04:17Z, **3 h 04 min**. The re-runs alone were 80 min
  of that. Before them, the parallel pass took 33 min.
- The 446 "over bar" verdicts are main's tests, not this PR's. Every one is
  a test main changed and main's own CI already timed against its bar. So a
  main merge also goes red on timings that are none of its business.
  The same diff base inflates the slow-set selection (`slow_set.is_edited`)
  the same way.

The previous head's job was cancelled at 62 min by a push, so an
orchestrator waited three hours believing it might be a hang.

## What would close it

"Edited in this diff" should mean edited by this PR. It should not
include what the PR carries in from main. One rule that does this: a file
counts as touched only if its HEAD blob differs from **both** the PR
base's and main's (`git rev-parse HEAD:<path>` against `<base>:<path>` and
`origin/main:<path>`). Tokens get the same filter: take `added_tokens`
only from hunks of files that survive it. Then:

- a main merge's diff is the merge's own conflict resolutions;
- an ordinary PR to main is unchanged, since there the base is main.

Check it against PR 9561's head: the count should fall from 36322 to the
resolution files' tokens. Also look at
`a-branch-with-two-merge-bases-marks-main-only-files-as-edited` (P3),
which has the same cause in another shape; this fix should close it too.
Pin the rule in the script's own tests (`check-fast-set-times.py`'s and
`slow_set`'s), with a fixture branch that merges a main commit.
