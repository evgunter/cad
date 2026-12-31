---
id: two-touching-walls-edges-a-few-microns-off-the-touch-are-called-a-crossing
kind: issue
title: Where two walls touch along a ruling, their edges some √ε beside it are called a crossing, though the walls stand apart there
status: open
opened: 2026-12-29
priority: P2
cost: M
---

## Pose

At ε 1e-9, `x` and `y` from the touch: a post of radius 0.5 m on `x < 0`, seams at π/2,
`z` from −3 to 3, kept under `z = y`, joined to a block (`x` ±0.2, `y` −0.2 to −0.05,
`z` −1 to 0). A stub of radius 0.25 m on `x > 0`, seams at 0.7, `z` from 0 to
`h` = 3.8147e-6 m. They touch along the ruling through the origin.

`A ∪ B` refuses `ResultInvalid`, one definite `BoundaryCrossesItself`, at
(−1.5e-11, `h`, `h`): where the post's slanted edge passes the stub's top rim.

## The finding is false

At `y = h` the post's wall is at `x = −h²/(2·0.5)` = −1.46e-11 m and the stub's at
`x = +h²/(2·0.25)` = +2.91e-11 m. The gap, 4.4e-11 m, is `3y²`: zero on the ruling alone
and nowhere negative. All of the post is on `x ≤ 0` there and all of the stub on
`x ≥ 0`, so neither passes through the other. The block is 0.05 m away.

Four faces are held at the point, each on one edge: the post's wall and its slanted face
on the slanted edge, the stub's wall and its top on the top rim.

Not traced: taken at one apex, the two walls' tangent planes do cross, since they lean
7.6e-6 and 1.5e-5 rad opposite ways, and the walls bend back long before that shows.

## How often, and how tall a stub

PR 12189's random set of a slanted post joined to a block, beside a stub (three ε).
212 of its operations built at c8d313bc90b, before main at eac1f04f501 was merged, and
are refused since, 206 of them by this finding. Main alone builds none of the 212.
The pose above is the one judged false by hand; the rest were not read one by one.

| ε | lost | stub height | above 1e-4 m |
|---|---|---|---|
| 1e-9 | 78 | 9.5e-7 to 3.1e-5 m | 0 |
| 1e-6 | 61 | 3.1e-5 to 9.8e-4 m | 48 |
| 1.37e-12 | 73 | 3.0e-8 to 9.5e-7 m | 0 |

The height goes with √ε. No union of the set with a stub over some 1·√ε gives the
finding, and 383 build with a stub from 2·√ε to 1 m. At ε 1e-6 that limit is a step of
about 1 mm. The two walls here part by ε at 0.6·√ε from the touch.

## Since when

PR 11081, the link of a point inside two edges (`crates/topo/src/census/inside_edges.rs`).
Over 288 unions of this kind at 1e-9 (posts cut and whole, four blocks, seams at 0, 0.7
and π/2, stubs from 3.8e-6 m to 1 m), 8 give the finding at its merge, d0ce4af3fa6, and
none at that merge's first parent. All 8 are the slanted post beside the 3.8e-6 m stub.
There all 8 build, one solid each.

## Near, and not shown to be the same

`a-self-touch-whose-edges-leave-off-the-tangent-plane-is-called-a-crossing`.

## Done when

The 8 unions give their volume, at three ε with `h` taken with √ε, and a pair of walls
that does cross there still gives the finding.
