---
id: the-interaction-limits-token-answers-401-so-the-collaborators-only-limit-is-not-re-armed
kind: issue
title: The nightly's interaction-limit job gets 401 on PUT /interaction-limits every night since at least 12-07, so INTERACTION_LIMITS_TOKEN is expired or invalid and the collaborators-only limit is not being re-armed
status: closed
opened: 2026-12-09
priority: P1
cost: E
refs: [8877]
closed: 2026-12-17
---

Filed by GREEN's `green/nightly-build-timeout` lane (PR 8877), from the
nightly triage of 12-10.

## What

`.github/workflows/nightly.yml`'s `interaction-limit` job ("re-arm the
collaborators-only interaction limit") PUTs
`/repos/<repo>/interaction-limits` with the `INTERACTION_LIMITS_TOKEN`
secret every night. On every scheduled nightly read, its annotation is
`PUT /interaction-limits answered 401`:

| nightly | head | answer |
|---|---|---|
| 47756289266 (12-07) | `059359cd12` | 401 |
| 47993928472 (12-08) | `cc5202b3e4` | 401 |
| 48236222323 (12-09) | `2acfd61461` | 401 |
| 48479865826 (12-10) | `4b00dc40d1` | 401 (job 148924516975) |

The job's unset-secret branch did not fire, so the secret is set: a 401
means GitHub refuses the token itself (expired, revoked or regenerated),
not that it lacks a permission (that would be a 403). Nights before
12-07 were not read.

## Why P1

The limit is set for six months at a time and re-armed nightly, so each
failed night is a night of that clock running down unwatched. When the
last good arm lapses, anyone can open issues and comment on the repo,
which `CLAUDE.md` ("The GitHub surface") treats as foreign input. The
expiry date was not read (the account's REST budget was spent when this
was filed): `GET /repos/evgunter/cad/interaction-limits` with an admin
token gives `expires_at`, and that date bands this row.

## Fix

Only Ev can do it: create a fine-grained PAT scoped to this repository
alone with Administration: write (the job's own error text says so), and
replace the repository secret `INTERACTION_LIMITS_TOKEN`. The next
nightly's `interaction-limit` job going green, with the expiry in its
step summary, closes this row. Nothing in the tree changes.

## Closed (2026-12-17)

The token was replaced. The nightly's `interaction-limit` job answered
401 through the 12-10 scheduled run and has passed on every run since,
from the 12-10 rerun (17:42 UTC) through 12-17's scheduled run
(49983283351, job 154069261559). `GET /repos/evgunter/cad/interaction-limits`
reads `collaborators_only`, expiring 2027-06-17T04:23:44Z: six months
from that night's arm.
