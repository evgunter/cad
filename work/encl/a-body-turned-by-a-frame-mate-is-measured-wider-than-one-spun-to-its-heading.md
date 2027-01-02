---
id: a-body-turned-by-a-frame-mate-is-measured-wider-than-one-spun-to-its-heading
kind: issue
title: A distance to a body turned by a frame mate is enclosed wider over a box than to the same body mated by a point and spun, and a drive loses leaves to it
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by DEMOS (PR 11609), writing the tour's four-link chain as mates.

The chain's claim is a `MeasurePrimitive::Distance` between two cylinder
walls, the tip pin's and a fixed target's (`crates/editor-core/src/eval/measure.rs`,
the cylinder by cylinder arm). The tip pin can be set on the last link's far
end by one frame mate, which turns it with the link, or by a mate of two
points and a spin to the link's heading. Both are one pose at `f64`, and over
a box both enclose the pin's axis alike, to 1e-9 mm. The distance is not
enclosed alike.

## Measured

At the default ε, on two leaves of the drive over the study (±0.03 rad at
every joint). `value` is the interval that the measure carries, and `read` is
what the claim "at most 1 mm" answers, after the read door:

| links, leaf | the tip pin is set by | value, mm | read |
|---|---|---|---|
| 3: joints in [−7.5, 0], [−30, −15], [0, 15] mrad | a frame mate | 0 to 5.06 | undecided (0.168 to 1.007) |
| | a point mate and a spin | 0 to 2.34 | holds |
| 4: joints in [−30, −15], [−30, −15], [−30, 0], [−30, 0] mrad | a frame mate | 0 to 17.08 | undecided (0.956 to 4.004) |
| | a point mate and a spin | 0 to 7.94 | violated |

With all its pins on frame mates the drive, at leaf budget 64, certifies 19
leaves at 3 links and none at 4. The same chain written with sums of
`L·cos` and `L·sin` certifies 21 and 2, and those are the pins
(`DRIVE_AT_THE_STUDY`, `demos/tour/src/chaintol.rs`).

A frame mate's motion is the target frame composed with the inverse of the
body's own, so the pin's rotation is a product where the spin's is one
`cos` and `sin` of the heading. That this product is what the distance is
widened by was read off the code and not traced.

## Reproduce

`demos/tour/src/chain.rs` at 78de4650be7 sets every pin by a frame mate: run
`the_drive_over_the_whole_study_splits_as_pinned` (`demos/tour/tests/chaintol.rs`)
there, and it stops at 3 links with `(19, 16, 3, 0)`. `drive::assertion_at` on
one of the leaves above answers for one box.

## What would close it

A body mated frame on frame is measured no wider than the same body mated by
a point and spun, so that a scene need not name a heading to keep its leaves.
