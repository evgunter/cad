---
id: a-donut-less-a-block-a-few-eps-past-its-side-reads-half-a-donut-too-much-volume
kind: issue
title: At ε 1.37e-12 a donut less a block's corner 4e-11 deep measures half a donut too much volume: the body is right, the mass reading is not, and it says so with no pad
status: open
opened: 2026-12-30
priority: P1
cost: M
---


Found by the matrix for the lane that cuts an edge at its touch of a wall; the answer is main's
(`657375b629e`) with and without that lane.

## Measured

`f64`, ε 1.37e-12. A block's corner edge runs along `z` through the origin, its sides the planes
`y = ±x` for `y > 0`, 1.5 long, over `z` −1 to 1. The donut, radii 0.4 and 0.1 about `y`, its seam turned
0.7 rad, has its middle at `x = −0.5 + 30 ε`, so the edge runs 4e-11 inside its outer equator.

| | Volume |
|---|---|
| the donut | 0.0789568 |
| shared, by an integral | 0.0006643 |
| donut − block, by the difference | 0.0782925 |
| donut − block, `mass_properties` | 0.1177710, pad 0 |
| donut − block, its mesh at δ 2e-2 and 5e-3 | 0.0722577, 0.0764478 |

The excess is 0.0394784, half the donut to twelve digits. `block ∪ donut` is over by the same in both
orders; `block − donut` and the meet are right. The body is one shell of five faces, three on the torus
and two planes, it passes tier 3, and its mesh closes, so the fault is the reading. At ε 1e-9 the same
pose, 3e-8 deep, reads right.

## Why

Not traced. Half a donut is what a torus face adds when a loop's turn about the tube is counted one half
off. The loops here have an edge about 1e-5 long at the notch's tip.

## Done when

The pose reads 0.0782925 or refuses.
