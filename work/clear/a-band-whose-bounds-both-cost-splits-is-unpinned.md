---
id: a-band-whose-bounds-both-cost-splits-is-unpinned
kind: issue
title: No row pins a band whose two bounds both cost splits and are both answered
status: open
opened: 2026-12-23
priority: P3
cost: M
---

The fused sweep's claim is that a band (`ClearanceBound::Within`)
splits as often as its costlier bound alone, not as the sum of the two.
`editor-core`'s
`m10_5_clearance_interval::a_band_whose_upper_bound_answers_at_the_root_splits_as_its_lower_alone`
pinned that with both of the tube's bounds undecided until DESIGN
`[verdicts.bound]` (PR 10161): its upper bound is now proved at the root
with no split, so the row pins only that an answered bound adds nothing.

One gap cannot leave both bounds of a band undecided (the lower is
undecided only in the band past the closest approach, the upper only in
the band short of it). A fixture where each bound costs splits and is
answered (say a pair whose closest approach the root's reading does not
see exactly, so the lower bound under it holds after some splits, and
whose farthest reach in scope needs splits to prove the upper bound)
would pin the max-not-sum claim again: `splits(band) ==
max(splits(lower), splits(upper))`, both nonzero.

Found by the review of PR 10161 (CLEAR cross-program sitting).
