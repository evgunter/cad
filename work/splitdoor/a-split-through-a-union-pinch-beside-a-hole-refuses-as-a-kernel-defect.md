---
id: a-split-through-a-union-pinch-beside-a-hole-refuses-as-a-kernel-defect
kind: issue
title: A split through a union's pinch refuses RingOutsideOuter when a hole runs through the section on one side of the pinch
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P1
refs: [a-sphere-cut-ins-meridian-mef-leaves-the-faces-rings-in-the-old-lune]
---


Found by SECTARMS while asking which other operator divides a face and
leaves the rings behind.

## What

The union of `crates/topo/tests/split_through_a_union_pinch.rs`, the L-prism
and the tilted cube pinching at `(1, 1, 1)`, holding a void `0.7 ≤ x ≤ 1.3`,
`0.3 ≤ y, z ≤ 0.6` in the prism, split by `x` = 1. Either way up it refuses
`Finish(ResultNotAtRest { RingOutsideOuter })` on the side `x ≥ 1`, at ε
1e-9. With the void in the cube instead (`1.8 ≤ y ≤ 2.1`, `1.2 ≤ z ≤ 1.5`)
it builds, right to the closed form; with both voids it refuses. The meet
with a half-space box on either side of `x` = 1 builds all of them, right to
the closed form.

## Where

`splitting/section_cones.rs`, `fuse_section_cones`. Its zero-length chord
divides the section face in two (`fuse::fuse`, `Fused::divided`), and the
rings stay on the piece that keeps the key, whichever piece they lie in.
Only a section face, a plane, is divided here, and tier 3 reads a plane's
rings against its outer loop, so the split refuses and returns no wrong body.

## Done when

Each ring goes to the piece it lies in, as `ChordJoiner::home_after_cut`
(PR 11398) does after a cut-in's `mef`, and the poses above build at the
three ε.

## Closed (2026-12-29), by SECTARMS

`fuse_section_cones` homes the rings of the face that its chord divides, right after the fusion
(`ChordJoiner::home_whole`). The void in the prism, in the cube and in both split either way up, right to the
closed form, tier 3: `a_hole_of_the_section_goes_to_the_piece_it_lies_in`.

So that no caller leaves the rings again, `Fused` hands out its two vertices only through `homing`, which
takes the step that homes them, or `consuming`, for a caller that keeps no piece. The zip and the full revolve
consume; the slit and this split home.

A section whose hole touches its outline at the pinch refuses earlier, in the finish:
`a-section-whose-hole-touches-its-outline-at-a-pinch-refuses-to-split`.
