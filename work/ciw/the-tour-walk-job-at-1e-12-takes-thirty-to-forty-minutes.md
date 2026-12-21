---
id: the-tour-walk-job-at-1e-12-takes-thirty-to-forty-minutes
kind: issue
title: the demos' tour walk at eps 1e-12 takes 30 to 39 minutes as its own job, past the 25-minute bar
status: open
opened: 2026-12-15
priority: P2
cost: M
---


Filed by the TESSLANE orchestrator, 2026-12-15, from PR 9329's hosted runs.

The job `demos (tour walk at eps 1e-12)` (`demos-walk` in
`.github/workflows/ci.yml`) was the last job to finish on both full runs
of PR 9329, a PR whose diff seeds geom-core:

| head | job started | job finished | length |
|---|---|---|---|
| `9490e5fa58` | 07:41:14Z | 08:10:51Z | 29.6 min |
| `415258be0f` | 12:04:26Z | 12:43:40Z | 39.2 min |

Both passed. On the second, the one step `the tour's scene walk at eps
1e-12` began at 12:04:57Z and ran to the end, so the whole length is that
step: its build and the one test `eps_regression::tour_runs_green_at_eps_1e_12`.
Which of the two the time went to is not measured here; the job's log has it.

The comment above the job says the walk takes 814 s alone on a hosted
runner (2026-12-10) and that splitting it out brings a demos run's longest
job to "about the build plus 814 s". The cache is restored with
`save-if: false` under the shared key `demos`, so a diff that seeds
geom-core rebuilds the tour's dependency tree in this job as well as in
`demos (tour + wild)`.

The bar (`memories/orchestration-model.md`, "Friction is a finding") is 25
minutes for a PR that seeds geom-core, time queued excluded. On the second
run every other job had finished by 12:29Z, so this job alone held `gate ok`
for a further 14 minutes.

## Per section, locally (2026-12-21, SECTARMS, PR 9744)

The walk alone (`demo-tour <outdir>` at ε 1e-12, `ci-tour`), on one
4-core box shared with other builds: main at `ffbf7a45e4` 1373 s (its
hosted figure is 814 s, so this box runs about 1.7 times slower), PR
7537's head 4993 s, and PR 9744 on that head 1378 s. Main's largest
sections here: the teapot 356 s, the Klein bottle's walls 276 s, the MC
density chain 249 s, the project box 186 s, the lily's walls 152 s.
Those five are 89% of it, so a walk under the bar's share of 25
minutes needs cuts there, below main.

