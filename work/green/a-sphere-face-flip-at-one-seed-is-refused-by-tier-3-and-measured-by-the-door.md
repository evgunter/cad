---
id: a-sphere-face-flip-at-one-seed-is-refused-by-tier-3-and-measured-by-the-door
kind: issue
title: sphere_face_flips at seed 0x2c1033c3fda9b095: one split-ball flip is refused by tier 3 while the door measures it
status: open
opened: 2026-12-03
priority: P1
cost: M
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

