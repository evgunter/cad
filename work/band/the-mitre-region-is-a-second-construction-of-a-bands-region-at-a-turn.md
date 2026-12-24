---
id: the-mitre-region-is-a-second-construction-of-a-bands-region-at-a-turn
kind: issue
title: The mitre section's region is a second construction of a band's region at a turn, beside blend::reach's
status: closed
opened: 2026-12-11
closed: 2026-12-24
priority: P3
cost: M
---

`sweep::blend::reach` already models a straight band's region, including how it ends at a mitre and at an overrun (the module docs' "The region", `crates/sweep/src/blend/reach.rs` ~34-42). The region is the cross-section bounded by the supports, the rays through the feet and the disk through the edge point, run over the edge's window and closed by the face it runs into. `sweep::blend::open::planar::mitre_region` builds a second region for the same band at the same turn: the hull of the edge's and trimlines' covers, for the mitre section's ball.

Two readings of one region can disagree about where the band ends. Owed: whether one home can serve both. Either `mitre_region` reads its ball off `reach`'s region, or both read one band-at-a-turn region; or the PR closing this row says why the two must differ (one is an exact membership test, the other a cover for a ball).

## Closed (2026-12-24, tracker clean-up): merged into `a-turns-mitre-region-holds-both-edges-runs-where-the-section-consumes-its-arc`

Both ask what region `mitre_region` should read; one decision answers both.
