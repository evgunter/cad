---
id: a-frame-spun-about-its-own-axis-moves-its-origin-over-a-box
kind: issue
title: A frame spun about an axis through its own origin moves that origin over a box of angles, and a four-link chain written so refuses
status: open
opened: 2026-12-26
---

Found by DEMOS (`demos/chain-kinematics`), writing the tour's four-link
chain as mates.

`PoseDef::Spin` of a frame is `turn.compose(frame)`
(`crates/editor-core/src/eval/wire/pose.rs`, `spin`, the `Frame` arm),
so its origin `p`, turned about an axis through `q`, is
`R·p + (I − R)·q`. The `Point` arm beside it takes `q + R·(p − q)`, and
its comment says why. When the axis is the frame's own (`q` is `p`), the
origin does not move, and over a box of angles both spellings widen it.

## Measured

At the default ε, `Sym<Interval>`, one leaf over `±0.03 rad` at every
joint, links of 12 mm. Each link is mated by its joint frame to its
parent's far end, and the joint's turn is written in one of three places.
Half-widths of the pin axes, along × across the chain, in mm:

| the turn is on | pin 2 | pin 3 | pin 4 | pin 5 |
|---|---|---|---|---|
| the parent's far end, `Spin` about its own `z` in the bar's space, carried by the parent | 0.032 × 1.080 | 0.223 × 2.534 | refuses | refuses |
| the parent's carried joint frame, `Spin` then `Slide` | 0.081 × 1.082 | 1.494 × 4.869 | refuses | refuses |
| the link's own joint frame, turned back, at its space's origin | 0.005 × 0.360 | 0.054 × 1.081 | 0.279 × 2.179 | 1.076 × 3.740 |

The reach across the chain is 0.360, 1.080, 2.158 and 3.595 mm. The
refusal, at link 4's pin: "the body is past the session box, or not shown
inside it (2): the edge's carrier has no cover: the line: a datum of it is
not a finite number". Pin 2's threefold width is the origin's own. What
makes the datum infinite two links on was not traced.

The three documents evaluate alike at `f64`, to 1e-17 m, so which side of
the mate an author writes the turn on decides whether the study can be
certified.

`demos/tour/src/chain.rs` writes none of them. It mates point on point and
spins each link by its heading, the sum of the joints before it, and its
pins are as narrow as the reach. The third form's extra width is the turns'
composition, which this row does not ask about; it leaves the four-link
drive with no certified leaf at 64 leaves, where the heading has two.

## What would close it

A frame spun about an axis its origin lies on keeps its origin, or the
`Frame` and `Flag` arms move theirs as the `Point` arm does. Then "the
parent's far end, turned by `joint_k`" is no wider than the link's own
frame turned back.
