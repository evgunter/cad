---
id: a-plane-touching-a-torus-off-its-seams-has-no-tangent-carrier
kind: issue
title: A plane touching a torus off its seams has no tangent carrier: a nodal or Villarceau touch stays Unminted(Tangent), and a point touch stops at the section certificate
status: open
opened: 2026-12-17
priority: P2
cost: H
refs: [c5-plane-torus-cone-cylinder-arms]
---


Filed by SECTTORUS's c5 survey (2026-12-17, main `8bb750d9d5`): the touching poses of U-H1 (`docs/GERM-TORUS-PLANE-FRAME-SPEC.md` §3) whose touch lies inside the torus's faces.

## Measured

The donut of `a-plane-tilted-45-degrees-against-a-torus-refuses-its-march-at-limb-three`, against half-spaces whose plane is tangent to it away from its seams. Every op, both orders, at ε 1e-6, 1e-9 and 1e-12:

- a plane parallel to the axis touching the inner equator (`x' ≥ 1.5`), and a Villarceau (bitangent) plane through the centre, each turned 40° about the axis so the touch is off the seam meridian: `GermSectionUnbuilt { why: Carry(Unminted(Tangent)) }`. The tangent component is minted in `pair_section::torus` `tangent_component` for `PtStance::Tilted(None)` and refused as `CarryRefusal::Unminted`.
- a plane touching the outer equator, turned 40°, and a plane tilted 30° touching the tube at one point: `FallbackExtentUnsupported`, the section certificate's `Refusal::Tangent`.

The same touches on the donut's seam meridian refuse earlier, in the reduction, as `CurvedBooleanUnsupported { Torus }` (pinned by `germ_plane_torus_frame::a_touching_plane_is_glued_along_a_parallel_and_refuses_elsewhere`). They are this row's too: TANG's `a-donut-resting-on-a-plane-along-a-seam-parallel-refuses-curved-boolean-unsupported` closed for the touch along a parallel, and measured that these three do not build off the seam.

## Coupling

SECTCONE's U2 (`the-plane-torus-conic-pairs-on-the-section-value`) moves the closed poses onto the carried lane and may change these payloads. Re-measure after it merges.

## Read 2026-12-26 (nothing run)

Question: is the re-measure under *Coupling* due? Yes. `the-plane-torus-conic-pairs-on-the-section-value` closed on 2026-12-17 (PR 9507), and the two kinds of touch in the table now read apart in the code.
- **A point touch** (the outer equator, the 30° plane): the value now names the point. `PlaneTorusMeridian::touch` (`crates/geom-brep/src/pair_section/plane_torus.rs`) returns the foot where the height has an extreme there, and the section certificate has a `Section::Touch` reading for a section that is one point. So `FallbackExtentUnsupported` from `Refusal::Tangent` may no longer be what these two poses answer.
- **A touch at a saddle** (the inner equator, the Villarceau plane): `touch` returns `None` by design ("at a saddle the section is a node"). The arm then lists one loop, `Unminted(Tangent)`, and `PairSection::carry` refuses it as before. This half likely stands as measured.

Next step: run the two point touches again. If they build, or refuse otherwise, the row narrows to the saddle.
