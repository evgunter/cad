---
id: a-frame-spun-about-its-own-axis-moves-its-origin-over-a-box
kind: issue
title: A frame spun about an axis through its own origin moves that origin over a box of angles, and a four-link chain written so refuses
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by DEMOS (PR 11609), writing the tour's four-link chain as mates.

`PoseDef::Spin` of a frame is `turn.compose(frame)`
(`crates/editor-core/src/eval/wire/pose.rs`, `spin`, the `Frame` arm), so
its origin `p`, turned about an axis through `q`, is `R·p + (I − R)·q`. The
`Point` arm beside it takes `q + R·(p − q)`, and its comment says why. When
the axis is the frame's own (`q` is `p`) the origin does not move, and over a
box of angles both spellings widen it.

## Measured

At the default ε, `Sym<Interval>`, one leaf over ±0.03 rad at every joint,
links of 12 mm. Each link's joint frame is mated to its parent's far end.
Half-widths of the pin axes, along × across the chain, in mm:

| the joint's turn is on | pin 2 | pin 3 | pin 4 | pin 5 |
|---|---|---|---|---|
| the parent's far end, about its own `z` | 0.032 × 1.080 | 0.223 × 2.534 | refuses | refuses |
| the link's own joint frame, turned back, its origin at its space's | 0.005 × 0.360 | 0.054 × 1.081 | 0.279 × 2.179 | 1.076 × 3.740 |

The chain reaches 0.360, 1.080, 2.158 and 3.595 mm across. At link 4's pin
the first refuses: "the body is past the session box, or not shown inside it
(2): the edge's carrier has no cover: the line: a datum of it is not a finite
number". Pin 2's threefold width is the origin's. What makes the datum
infinite two links on was not traced.

Both evaluate alike at `f64`, to 1e-17 m. The first is what a user writes.

## Reproduce

The second is `demos/tour/src/chain.rs` at 98c1ba28a44, in `chain`. For the
first, change there how link `k > 1` is placed, so that the turn is on the
parent's side, inside the pose that the parent carries:

```rust
let turned = moved_frame(far_end.clone(), &[FrameMove::Spin(TargetAxis::Z, turn(k))]);
mated(rec.doc(), &bar_joint, parent, &turned)
```

Then run `the_whole_study_certifies_at_every_link_count`
(`demos/tour/tests/chaintol.rs`). `chaintol::certified_pin_boxes` reads the
half-widths. The chain itself now mates point on point and spins each link by
its heading, which is as narrow as the reach.

## What would close it

A frame spun about an axis its origin lies on keeps its origin, or the
`Frame` and `Flag` arms move theirs as the `Point` arm does. A carried pose
moved from outside is wide for another reason:
`work/encl/a-pose-moved-where-a-copy-carries-it-reads-its-own-axis-back-through-the-carrying-map.md`.
