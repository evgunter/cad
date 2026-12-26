---
id: the-depth-gap-fuzz-samples-a-circle-its-own-frame-is-not-square-to
kind: issue
title: The depth gap's fuzz samples a tube on a direction it never squares, so a near-parallel draw reads as past a sound bound
status: closed
opened: 2026-12-24
priority: P2
cost: E
closed: 2026-12-24
pr: 10431
---


Found by LATHE's PR 10431, on its hosted run at ε 1.37e-12. It is main's: the
same draw fails at `8c8754a71a`, with the same number.

## What

`topo census::depth_gap_fuzz::no_sampled_depth_lies_past_its_bounds` goes red
at `CAD_FUZZ_SEED=0xe4c28e4d0bedc812`, effort 1, draw 500, in the `Interval`
lane: a sample on a ring of major radius 1.734 and minor radius 0 reads
2.864e-14 deeper than the certified bound, `1.1127916418346138`, about a
circle of radius 1.2067. (The hosted run, one merge of main earlier, read
2.620e-14.)

**The bound is sound. The sample is off the piece.** `draw` makes the tube's
`e1` from a random direction by one `split` from the normal `n`
(`crates/topo/src/census/depth_gap_fuzz.rs:251`). A direction near `n` loses
its digits there, and here `n·e1` is 2.6e-14 where a square pair has about
1e-16. `Frame::new` squares the pair that it is given; the samples are taken
on `e1` as it stands. In 50-digit arithmetic:

| | |
|---|---|
| the sample's distance from the ring's plane | 4.54e-14 |
| the ring's greatest depth, its frame squared | 1.112791641834605153 |
| the same on `e1` as drawn | 1.112791641834645170 |
| the certified bound | 1.1127916418346138 |

`SAMPLE_REL` allows a sample 5e-15 of the draw's scale, for its rounding,
which this is not.

## What it asks

`e1` squared a second time before the samples are taken:
`split(e1 / e1.norm(), n).0`, then its norm. Tried on
`8c8754a71a`: the seed passes, and a run at effort 100 (60,000 draws, seed
`0x70ea5d6d66163585`) has its worst sample 2.4e-16 of the scale past an
`Interval` bound.

## Done when

The seed above passes with `SAMPLE_REL` where it is.

## Closed

PR 10431. `square_to` takes the component along the normal off twice, and
`draw` reads its direction there. The seed passes, and
`a_ring_drawn_near_its_normal_is_sampled_on_itself` holds the draw as an
ordinary row; both are red with one squaring. `carrier`'s samples stand on the
frame that `Frame::new` squared, so they needed nothing.
