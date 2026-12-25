---
id: a-leaning-wall-beside-a-round-hole-is-asked-whether-it-runs-along-it
kind: issue
title: A plane side that leans by a parameter beside a round hole is asked whether it runs along the hole's axis, though the two faces stand apart
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by the document of
`a-line-against-a-wall-and-a-spiric-against-a-plane-answer-clear-past-an-open-drift`
(`crates/editor-core/tests/an_edge_leaning_beside_a_round_hole_interval.rs`).

**The poses**, eps 1e-9: a plate `[-1, 1]²`, 0.4 high, with a hole of radius
0.3 about its middle, and a block inside its material, from 0.1 to 0.3 high,
whose top slides along `x` by a parameter drawn at zero. So its sides are
square to the plate at the nominal and lean at every other member. Union and
subtraction read alike in each.

| The block's outline | over the box |
|---|---|
| `[0.32, 0.7] × [0.1, 0.6]`, outside the wall's bounding box | the `f64` record whole, nothing open (± 1e-5) |
| the triangle (0.25, 0.25), (0.7, 0.04), (0.04, 0.7), one corner inside that box, every side's plane clear of the cylinder | no leaf certifies (± 1e-6, ± 1e-4) |
| `[0.27, 0.7] × [0.25, 0.6]`, one side's plane cutting the cylinder past the side's end | builds with one question open (± 1e-5) |

The open question is `SectionPoseRead::PlaneCylinderParallel`
(`crates/geom-brep/src/intersect.rs`), Zero at the nominal. The box is right
to leave it open. An edge within the wall's bounding box brings its two sides
there with it, so wherever the edge is asked about the wall, so are they.

**With the block inside the hole**, over `[-0.1, 0.1] × [-0.12, 0.13]` and
standing through it, the same question is open twice and the boolean refuses
(`FallbackExtentUnsupported`, "tangent or near-tangent carriers and no crossing
layer saw an event").

**Not traced:** which reader asks. The planar kind of the same question is
`faces-parallel-at-the-nominal-alone-leave-every-leaf-that-holds-it-open`.

**What may cure it:** two faces that stand clear of each other need no answer
on how their surfaces meet.

**Done** when the last three poses certify over `± 1e-5`.
