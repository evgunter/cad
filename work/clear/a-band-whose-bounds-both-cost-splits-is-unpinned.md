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
`m10_5_clearance_interval::a_band_costs_the_larger_of_its_bounds_not_their_sum`
pins that with both bounds undecided: its lower bound varies over the
box, which is what lets one gap leave both open (at fixed bounds the
lower is undecided only in the band past the closest approach, the upper
only in the band short of it). No row pins it where both are answered.

A fixture where each bound costs splits and is
answered (say a pair whose closest approach the root's reading does not
see exactly, so the lower bound under it holds after some splits, and
whose farthest reach in scope needs splits to prove the upper bound)
would pin the max-not-sum claim again: `splits(band) ==
max(splits(lower), splits(upper))`, both nonzero.

Found by the review of PR 10161 (CLEAR cross-program sitting).
