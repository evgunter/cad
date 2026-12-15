---
id: main-red-review-4781-touch-pairs-refuse-a-box-on-a-seam-as-curved-pierce-unsupported
kind: issue
title: Main red: review_4781_touch_pairs_every_op's box on a seam refuses CurvedPierceUnsupported at 1e-9 and 1e-12
status: open
opened: 2026-12-15
---


**Found by** ONEROUND's `oneround/box-certify-ask` (PR 7272) on its last
merge of main, 2026-12-15, and reproduced on clean `origin/main`
`e31ee4e302` (local run, CI's opt-levels, `--ignore-default-filter`).

`sweep`'s `review_4781_r1_probes::review_4781_touch_pairs_every_op`
(`crates/sweep/tests/review_4781_r1_probes.rs:462`, the row's
`assert!(bad.is_empty())`) is red at ε 1e-9 and 1e-12. Every bad line is
the pair `box on seam` at scale `s = 3e2` (both orders, `-y` and
`full height`), each of its four ops refused
`CurvedPierceUnsupported { face: FaceKey(2v1), edge: EdgeKey(1v1) or
EdgeKey(2v1), .. }`. The row admits that refusal only for a `cyl ` pair
past its headroom (`review_4781_r1_probes.rs:447`), so a box on a seam
at 300 m is outside what it admits. The same messages on PR 7272's head.

Not bisected. Distinct from
`work/shell/main-red-two-review-4781-rows-refuse-at-limb-2s-kernel-limit-since-5728.md`
(that row's stop is limb 2's kernel limit at 1e-12) and from
`work/green/main-red-eps-sweep-rows-red-with-the-old-trig-at-1ba48c089a.md`.
