---
id: a-clearance-refusal-with-an-unscaled-pair-states-no-size
kind: issue
title: A clearance refusal whose failing pairs include one whose setback does not scale with the size states no size that passes
status: closed
opened: 2026-12-14
priority: P2
cost: M
refs: [a-failure-reads-in-kernel-vocabulary]
branch: ux/blend-size
closed: 2026-12-24
pr: 10309
---

## Finding

PR 9168 (round 3) states a size that passes a blend's clearance refusal
only where the blend door has shown it, starting from the candidate
the clearance screen hands it (`ClearanceScreen::finish`,
`crates/sweep/src/blend/battery.rs:857`). The screen hands none when
any failing pair states no bound of its own, or a refusal of another
kind stops the screen first. The public `face_clearance` pairs never
state one: their claim has `size: None`
(`crates/sweep/src/blend/battery.rs:694`). A pair whose room is used up
by the band's escalation threshold states none either. Which of these
stops each refusal below is not yet split out.

On the holed plates of `a_stated_bound_is_a_size_that_builds::on_holed_plates`
(80 x 50 x 100 mm, fillet and chamfer at 120, 60, 49, 28, 22, 12 and 7 mm
on every edge, release build), the refusals split:

| hole | states a size that builds | clearance, no candidate | no clearance search |
|---|---|---|---|
| centre (40, 25, r 5) | 40 | 40 | 56 |
| near (40, 10, r 5) | 32 | 60 | 46 |
| big (40, 25, r 15) | 24 | 64 | 68 |
| corner (12, 12, r 4) | 28 | 60 | 52 |

The middle column is clearance refusals that state no number because no
candidate reached the door. They cost no search (0.02 to 0.18 ms, a
build is about 3 ms), so the rate is the finding, not the cost.

## What would close it

Each failing pair's own bound, where its setback scales with the
request's size (`scaling_size`), threaded into the `face_clearance`
pairs as the consumption sweep's pairs already do; or the door
searching from the requested size when no candidate reaches it, which
costs the steps a candidate saves.


## Closed (2026-12-24)

PR 10309. Every pair has a share of the asked size that it has room for, so none leaves the screen without a candidate, and the search starts from the body where the refusal gives it no place to start. The other refusals that name a smaller size and state none are on `band/an-oversize-second-fillets-refusal-prints-its-predicate-and-not-the-size-that-fits`.
