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

**Also at ε 1e-12, and why the row refuses it** (folded in from a
duplicate filing, `main-red-review-4781-touch-pairs-refuse-a-box-on-a-seam-as-curved-pierce-unsupported`,
by ONEROUND's `oneround/box-certify-ask`, PR 7272, 2026-12-15): reproduced
on clean `origin/main` `e31ee4e302` at CI's opt-levels, red at ε 1e-9
and 1e-12. Every bad line is the pair `box on seam` at `s = 3e2`, both
orders (`-y` and `full height`), each of its four ops refused
`CurvedPierceUnsupported { face: FaceKey(2v1), edge: EdgeKey(1v1) or
EdgeKey(2v1), .. }`. The row admits that refusal only for a `cyl ` pair
past its headroom (`review_4781_r1_probes.rs:447`), so a box on a seam at
300 m falls outside what it admits.
At 1e-12 the lines read `past_headroom=true`. The four ops refused are
`Union`, `AMinusB`, `BMinusA` and `Meet`, in both orders (`ab`, `ba`):
`full height` refuses on `EdgeKey(1v1)`, `-y` on `EdgeKey(2v1)`, and
the face is `FaceKey(2v1)` in every line.

**The least admitted ε, 1.37e-12, reads the same** (2026-12-24, ONEROUND,
`oneround/least-eps-rows`): the same 16 lines, with the far scale brought
inside that ε's stored-extent bound (`far_scale`).

## Done when

The box-on-seam touch pair at the default ε builds, or the row pins
its refusal with a reason, and the slow row is green at the default ε.
