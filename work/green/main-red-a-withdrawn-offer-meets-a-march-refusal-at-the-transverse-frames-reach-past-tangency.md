---
id: main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency
kind: issue
title: Main red (slow set): offer_rows::every_withdrawn_tolerance_stays_withdrawn, a withdrawn offer meets MarchRefuses at transverse_frame_reach_past_tangency
status: open
opened: 2026-12-11
priority: P3
cost: M
---


Found twice on 2026-12-11 by ONEROUND lanes running the slow set, neither of which changed the test or its subject:

- a reviewer of PR 8333, on clean main at `bdc488b88d`: `topo` `boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn` fails with `transverse_frame_reach_past_tangency: at 4.95e-10 the withdrawn offer meets MarchRefuses … : Pass`;
- the sine-pose lane (PR 9005), on its merge base `0b4ea1f793`, run locally, and again in that PR's hosted run 48882289601 (job "slow set (the tests this diff adds or edits)").

The reviewer's first read of the same slow walks on 2026-12-05 did not have it, so it turned red on main between then and `bdc488b88d`. No bisect was run and no cause is known. The test is a slow-set row, so a PR sees it only when its diff names the test or edits its file, and the nightly otherwise.

Not confirmed by this filer on current main: the two runs above are the lanes' reports.

2026-12-11, confirmed on main (CIW, PR 8992): `probe.yml` run 48872965324
on main fails the row with the same text. It has since redded the slow set of
every census PR whose diff edits `offer_rows.rs` or topo (8992, 9342).

2026-12-18 (SECTCONE, PR 9560 fix pass): still red. CI run 50218500276
on the PR's head `1598221d4a`, job "slow set (the tests this diff adds or
edits)", fails only this row with the same text ("at 4.949999999999999e-10
the withdrawn offer meets MarchRefuses(\"limb 3 (uniqueness tube) is
undecided\"): Pass"); the other 140 slow rows pass. PR 9560 runs it because
it edits topo's boolean refusal code, not the case or the transverse frame.

2027-01-02 (PR 12428, run 53347807419, slow set topo 2/2): still red, with
the same text. The PR edits `refusal_routes.rs`, and not the case, the march
or the transverse frame. Not replayed on main.
