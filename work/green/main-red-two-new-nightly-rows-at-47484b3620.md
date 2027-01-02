---
id: main-red-two-new-nightly-rows-at-47484b3620
kind: issue
title: Two new reds in the 1-1 nightly at 47484b3620
status: closed
opened: 2027-01-01
closed: 2027-01-01
priority: P1
cost: M
---


The 2027-01-01 nightly (run 53094285099, main at 47484b3620) fails 100 tests (108 on 12-31), 2 of them not failing on 12-31. Each is greened per the charter; a fuzz seed (draft_beside's random draft) is held on its owner's row. Both CI alarms are green again.

| test | failed at ε |
|---|---|
| `sweep::all draft_beside::a_random_draft_beside_another_solid_is_the_draft_alone` | least  |
| `topo::all the_fin_crown_winds_as_a_solid::every_poked_crowns_crossing_faces_are_never_read_embedded` | default  |

## Lane B's two rows (GREEN, lane B, PR 12409)

| test | at ε | what | row |
|---|---|---|---|
| `sweep::all draft_beside::a_random_draft_beside_another_solid_is_the_draft_alone` | least | a fuzz seed (`0xd3ef7a62a36a4f0b`), red on main `d563f8d3dab` too. No wrong answer: the draft says a ball clear that the row's oracle calls 0.19 deep, and the oracle's 4,000-round projection has not converged on the thin wedge the slope of 0.0099 adds (converged, the ball is 0.20 clear). Held as a seed, P2 | `work/bypiece/at-one-seed-the-draft-beside-rows-distance-oracle-stops-short-on-a-thin-wedge-and-calls-a-clear-ball-deep.md` |
| `topo::all the_fin_crown_winds_as_a_solid::every_poked_crowns_crossing_faces_are_never_read_embedded` | default | a timeout, not a wrong answer: past the 1,800 s at the default ε as on 12-29 and 12-30 (it passed on 12-31), 1,287 s at the least ε, no pair read `Embedded` in any run that finished. Held on the row that holds its cost | `work/embedchart/two-faces-that-share-a-vertex-alone-and-touch-anywhere-in-the-band-spend-the-pair-budget.md` (noted) |

Nothing here traces to NEARPOINT.

## Closed (2027-01-01)

Both are held by lane B in PR 12409: the draft seed on a BYPIECE P2 (the draft is right; the test's distance oracle had not converged) and the fin crown's timeout on EMBEDCHART's pair-budget row. Neither is a wrong answer.
