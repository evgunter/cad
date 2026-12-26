---
id: a-drafts-run-reports-gate-ok-green-with-every-job-skipped
kind: issue
title: A draft's run reports gate ok green with every job skipped, and that green stays on the head once it is ready
status: open
opened: 2026-12-24
---


A push to a draft runs the workflow with every job switched off
(`.github/workflows/ci.yml`, "draft PR: nothing runs until it is marked ready
for review"). `gate ok` still runs, sees only skipped jobs, and concludes
`success` on the head's sha. Marking the PR ready starts a second run on the
**same sha**. Until that run's own `gate ok` finishes, the only concluded
`gate ok` on the head is the draft's green one.

So whoever reads "is `gate ok` green on this head?" merges a PR that nothing
tested. GitHub allows it, since the PR is no longer a draft.

**It happened:** EMBEDGATE's orchestrator merged PR 10353 so on 2026-12-24
(08:41Z, e6e16593198). The last commit was pushed at 08:25Z on the draft, the
PR marked ready seconds later, and the draft's `gate ok` finished at 08:37Z,
after both.

**Fix, either:** `gate ok` on a draft doesn't conclude `success` (skipped, or
named otherwise: "draft: nothing ran"); or it reads the draft flag and fails
with that message. A red cross on every draft is the cost of the second.
Whatever reads the check must keep working on a tracker-only PR, whose jobs
are skipped rightly.

**Until then:** ask for a finished, green `test (kernel)` (or whichever row the
diff seeds) on the head, and a `gate ok` that started after it; or mark the PR
ready before the last push.
