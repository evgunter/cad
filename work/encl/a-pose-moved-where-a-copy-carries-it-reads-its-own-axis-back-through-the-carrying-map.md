---
id: a-pose-moved-where-a-copy-carries-it-reads-its-own-axis-back-through-the-carrying-map
kind: issue
title: A pose moved after it is carried reads its own axis back through the carrying frame's inverse, since each read of the pose mints that frame anew
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by DEMOS (PR 11609), writing the tour's four-link chain as mates.

`moved_frame(base, …)` slides `base` along its own axis, so the evaluator
reads `base` twice: as the pose, and as the axis. Where `base` is
`PoseDef::Carried`, each read answers a frame minted by `Frame::moved`
(`crates/editor-core/src/eval/framed.rs`), and `Frame::same` compares the two
by `Arc` pointer. They differ, so `Posed::read_into` maps the axis by
`R⁻¹·R`, which over a box is not the identity.

## Measured

At the default ε, `Sym<Interval>`, one leaf over ±0.03 rad at every joint.
Link 1 is a 12 mm bar spun about the world's `z`. A pin is mated by a frame
mate to the bar's far end, which is its joint frame slid 12 mm along its `x`.
The pin axis's half-width, along × across, in mm:

| the slide is | half-width |
|---|---|
| inside the carried pose, `Carried { pose: Slide(joint) }` | 0.005 × 0.360 |
| on the carried pose, `Slide(Carried { pose: joint })` | 0.081 × 1.082 |

The far end reaches 0.360 mm across. The two are one pose and agree at `f64`.

With each joint's turn written on the carried frame too, a chain is
0.081 × 1.082 at pin 2 and 1.494 × 4.869 at pin 3, and link 4 refuses.

## Reproduce

`demos/tour/src/chain.rs` at 0b9578a7289 writes that chain: `hinge`, in
`chain`, is `moved_frame(joint_of(parent), …)`. Run
`the_whole_study_certifies_at_every_link_count`
(`demos/tour/tests/chaintol.rs`) there, and read the half-widths with
`chaintol::certified_pin_boxes`.

## What would close it

One carried pose read twice in a definition answers one frame: `Frame::same`
knows two maps by the copy and the frame that they came from, or the evaluator
shares the frame of a pose it has already carried.
