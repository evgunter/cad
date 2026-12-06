---
id: a-sphere-face-flip-at-one-seed-is-refused-by-tier-3-and-measured-by-the-door
kind: issue
title: sphere_face_flips at seed 0x2c1033c3fda9b095: one split-ball flip is refused by tier 3 while the door measures it
status: closed
opened: 2026-12-03
priority: P1
cost: M
closed: 2026-12-05
branch: green/sweep-pins
---

Found by EMBEDCHART's `embedchart/sphere-corner` fix pass (PR 8049)
while re-running the census door. The fuzzer
`sweep`'s `sphere_face_flips_are_refused::every_sphere_face_flip_is_refused_and_named`
fails at one seed, on this PR's head (`15f88d5d53`) and on its merge
base with main (`01a293b5d5`) alike, dev profile at opt-level 1:

    1 of 106 flips: [
        "split ball: tier 3 passes = false, the door measures = true",
    ] reproduce with CAD_FUZZ_SEED=0x2c1033c3fda9b095 CAD_FUZZ_EFFORT=1

(`crates/sweep/tests/sphere_face_flips_are_refused.rs`, the closing
assertion). Tier 3 refuses the flipped split ball, as it should, but the
door's measure does not agree with it on that flip. Not reproduced at
the default CI seed; a red nightly will show it on whichever seed draws
it.

## Owed

The flip read at that seed: which face, and why the door measures
what tier 3 refuses. Then the fix, with this seed pinned as an ordinary
deterministic row beside it.


## Closed

Not one seed: the failing body is the fixed split-ball control beside
the search, which draws nothing from the seed. The nightlies of
2026-12-03 to 12-05 show the same line at five seeds, at default ε and
1e-6, and it passed on 2026-12-02's. Bisected to PR 7941 ("tier 3 checks
maximal faces", first-parent merge `641b6f38f1`): the row passes at
`3a83e08114` (run 47580139706, which is red on `review_curved` alone)
and fails at `641b6f38f1` (run 47581085514).

GREEN (`green/sweep-pins`) moved the control into its own deterministic
row,
`a_split_ball_and_a_split_double_cover_read_alike_at_tier_3_and_the_door`.
It is held with `test_utils::pinned_red` at every ε row on exactly this
failure (red the same way at 1e-12 too, probe run 47583099965). The search runs unpinned. The fix is STRUT's
`the-split-ball-control-is-refused-at-rest-and-measured-by-the-raw-door`.
