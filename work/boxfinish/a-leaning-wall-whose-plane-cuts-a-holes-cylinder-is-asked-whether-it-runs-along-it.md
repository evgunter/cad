---
id: a-leaning-wall-whose-plane-cuts-a-holes-cylinder-is-asked-whether-it-runs-along-it
kind: issue
title: A leaning wall whose plane cuts a round hole's cylinder is asked whether it runs along the hole's axis, though the two faces stand apart
status: open
opened: 2026-12-25
priority: P2
cost: M
---


Found by the document of
`a-line-against-a-wall-and-a-spiric-against-a-plane-answer-clear-past-an-open-drift`.

**The pose**, eps 1e-9: a plate `[-1, 1]²`, 0.4 high, with a hole of radius
0.3 about its middle, and a block over `[0.27, 0.7] × [0.25, 0.6]` inside its
material, from 0.1 to 0.3 high, whose top slides along `x` by `0 ± 1e-5`. The
block's side at `x = 0.27` is drawn square and leans at every other member.
Its plane cuts the hole's cylinder at `y = ±0.13`, and the side itself starts
at `y = 0.25`, clear of the wall.

**What it does.** The union and the subtraction both build over the box, with
one question open: `SectionPoseRead::PlaneCylinderParallel`
(`crates/geom-brep/src/intersect.rs`), Zero at the nominal. The box is right
to leave it open. A block over `[0.32, 0.7] × [0.1, 0.6]`, whose planes all
miss the cylinder, takes the `f64` record whole.

**With the block inside the hole**, over `[-0.1, 0.1] × [-0.12, 0.13]` and
standing through it, the same question is open twice and the boolean refuses
(`FallbackExtentUnsupported`, "tangent or near-tangent carriers and no crossing
layer saw an event").

**Not traced:** which reader asks. The planar kind of the same question is
`faces-parallel-at-the-nominal-alone-leave-every-leaf-that-holds-it-open`.

**What may cure it:** two faces that stand clear of each other need no answer
on how their surfaces meet.

**Done** when both poses certify over `± 1e-5`.
