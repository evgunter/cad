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
4-core box shared with other builds. Main at `ffbf7a45e4` ran twice:
1373 s beside other builds (load 2–4) and 1273 s nearly alone (load 1–2).
Its hosted figure is 814 s, so this box runs 1.7 and 1.56 times slower.
PR 7537's head took 4993 s, and PR 9744 on that head 1378 s (built at
`c7fecb6`, load 1–2). Main's largest sections, loaded and then quiet:
the teapot 356 and 346 s, the Klein bottle's walls 276 and 273 s, the
MC density chain 249 and 259 s, the project box 186 and 141 s, the
lily's walls 152 and 145 s. Those five are 89% and 91% of the two runs,
so a walk under the bar's share of 25 minutes needs cuts there, below
main.

## A rough reading with PR 7537 merged (2026-12-23, PR 9816)

The one test `eps_regression::tour_runs_green_at_eps_1e_12` passed in
3598 s at `3dec8ce9fd`, which holds PR 7537, on a 4-core box that times
the gate's reference workload at 1.57 times the median hosted runner.
Rough: clippy, a build and a test run went on beside its second half. The
teapot section took over 11 minutes before any of them started, and two
stack samples taken in it were both in `topo`'s validation of a Boolean
(`topo::boolean::ops::gate`, `tier3_local_checks_marked`).
## The Klein bottle's walls on the exact loop (2026-12-23, SECTARMS)

With the bottle's loop swept by `path_sweep`, walls 3 and 4 each run one
torus/torus march to its cell budget before they refuse
(`work/sectarms/the-interior-loop-guard-reads-two-whole-tori-where-the-faces-are-far-apart.md`).
On a 4-core box, the two partly side by side, each wall's join alone took:

| ε | union (wall 3) | subtract (wall 4) |
|---|---|---|
| 1e-6 | 23 s | 20 s |
| 1e-9 | 89 s | 60 s |
| 1e-12 | 498 s | 374 s |

That is no slower than the loop it replaces, which was fitted through 13
stations. The rows that run both joins, side by side on one box with main
`8cb2b5b749` merged and other builds going on, took:

| ε | exact loop (`klein`) | fitted loop (`rim_tangent_loft`) |
|---|---|---|
| 1e-9 | 175 s | 977 s |
| 1e-12 | 1196 s | 1224 s |

The 157 and 152 s that `work/splice/curved-demo-joins-build.md` gives for the
fitted loop at 1e-12 are from a main where its joins stopped earlier.
