---
id: main-red-review-4781-touch-pairs-refuses-curved-pierce-unsupported-at-the-default-eps
kind: issue
title: main red: review_4781_touch_pairs_every_op refuses CurvedPierceUnsupported on the box on its seam at the default eps
status: open
opened: 2026-12-15
priority: P2
cost: C
---


Seen by the `oneround/hull-stop` lane (PR 9029) while running the slow
rows its limb-2 change could reach, and run on `origin/main` itself at
`248be86ebf` (a local debug build, default ε, `--ignore-default-filter`):
`sweep` `review_4781_r1_probes::review_4781_touch_pairs_every_op`
(`crates/sweep/tests/review_4781_r1_probes.rs`, the assertion at line 462)
fails in 53.6 s with

```
eps 1e-9 box on seam, full height s=3e2 ab coarse=false past_headroom=false | Union: REFUSED CurvedPierceUnsupported CurvedPierceUnsupported { operand: A, face: FaceKey(2v1), edge: EdgeKey(1v1), band: Band { zero: 1e-9, escalate: 1e-8 } }
```

and the same for `AMinusB` and `BMinusA`. The open rows on this test
(`work/shell/main-red-two-review-4781-rows-refuse-at-limb-2s-kernel-limit-since-5728.md`,
`work/green/main-red-eps-sweep-rows-red-with-the-old-trig-at-1ba48c089a.md`)
name its 1e-12 kernel-limit pin, not this default-ε refusal. The PR 9029
head fails the same way, so the limb-2 change did not cause it. Not read
further: which merge turned it red.

## Done when

The box-on-seam touch pair at the default ε builds, or the row pins
its refusal with a reason, and the slow row is green at the default ε.
