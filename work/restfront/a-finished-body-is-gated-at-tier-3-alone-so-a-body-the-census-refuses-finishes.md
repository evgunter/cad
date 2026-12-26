---
id: a-finished-body-is-gated-at-tier-3-alone-so-a-body-the-census-refuses-finishes
kind: issue
title: A finished body is gated at tier 3 alone, so a body the census refuses finishes and reaches every door as an operand
status: open
opened: 2026-10-21
refs: [boolean-door-runs-the-census-over-its-result]
priority: P1
cost: H
---


Found by FLUSH's fin-crown unit (PR 5534) and its review. Filed here
because the gate is `validate.rs`'s and `props.rs`'s at-rest policy.

## The contract

`crates/topo/README.md` (tier 3, "A **finished body** (`AtRestBody`)
passes tier 3′ against its own contact records: none, for a body that
touches nothing, where the census must find no coincidence at all.
Every door that returns or consumes one pays that gate once, at the
door that built it."). REACHHOLD's
`boolean-door-runs-the-census-over-its-result` reads the same bar from
`docs/DESIGN.md` for the boolean's result.

## What the code does

- `AtRestBody::validate` (`validate.rs`, near line 9811) is "the one
  constructor of `AtRestOutcome::Validated`", and it runs
  `validate_geometric`: tier 3 alone, with no census.
- `AtRestPolicy::gate_at_rest_kept` at `f64` (`props.rs`, near line 4795)
  is `AtRestBody::validate`, and so is every finisher built on it
  (`test_support::finished`, the fixtures' `*_kept`).
- The boolean door reads an operand through `reduce::gate_operand`
  (scaffolding and edge carriers) and, only for an operand with no
  verdict, `reduce::gate_unverdicted_operand` (`ops.rs`, near line 761):
  tier 2, check 7 and check 10, and check 11. Its doc says a `Validated`
  operand's tier-3 verdict covers orientation. No census runs on an
  operand.
- Tier 3′ runs at the door only through
  `AtRestPolicy::gate_at_rest_declared`, which editor-core calls over a
  product's aggregate (`editor-core/src/product.rs`, near line 1274). No
  topo door calls it on its own operands or results.

So a body the census refuses can still finish, and reach every door as
an operand.

## Witnesses

- **The fin crown on its old bottom.**
  `meeting::posed_crown_kept(&fin(), [0.0, 0.2, -0.6], pose, tol)` finishes
  at every pose, yet `validate_pseudomanifold` with no contacts refuses
  it with two `EdgeFacePierce`. Its faces cross; the exact test is in
  `crates/topo/tests/the_fin_crown_winds_as_a_solid.rs`. SECTOR's
  `a-thin-fin-voids-boolean-refuses-tier-3-prime-with-an-edge-face-pierce`
  was this body's pierces seen through a boolean result.

FLUX's seam-region witness B (the 1e-12 dimple's flip) was a second
witness: the census refused it `CensusEscalated` while the gate passed
it. Since PR 5516, check 6 refuses it at tier 3
(`SeamRegionOvercovered`). The old crown is a fixture.

- **A verb-built one: a leaning extrusion** (2026-12-24). A profile of
  lines extrudes along any vector out of its sketch plane, and the walls
  stand closer than the profile's sides the shallower the vector is against
  the plane. The unit square at ε = 1e-9 along `(60, 80, 3e-8)` stands two
  opposite walls 3.75e-10 apart: `extrude` returns it finished, and
  `validate_pseudomanifold` with no contacts refuses it with 14 findings,
  the first `UnrecordedContact { VertexOnFace }` at margin −3.75e-10.

  One sample of 189 sweeps (three polygons, three headings) finished 153, of
  which the census refused 22: 7 first on an unrecorded contact, 15 first on
  an escalation. **All 22 belong to this row.** The least distance from a
  vertex to a wall it is not on, computed in closed form, is under ε for the
  7 and in `[ε, Kε]` for the 15, and for each of the 15 it is the margin of
  the first finding. The sample bounds nothing. Each of these, outside its
  runs and heights, is finished by `extrude` and refused by the census too
  (ε = 1e-9; PR 10404's review):

  | profile | heading (rad) | run along the plane | height | nearest approach of two walls |
  |---|---|---|---|---|
  | unit square | 0.6435 | 3 | 22ε | 9.2e-9 |
  | 1 × 0.01 rectangle | 0.3 | 0.3 | 88ε | 9.9e-9 |
  | 1 × 0.001 rectangle | 2.2 | 30 | 22 500ε | 9.3e-10 |

  Others of the family do refuse at the finish
  (`UnrecordedContact { EdgeEdgeOverlap }`, `OrientationUndecided`,
  `MergeUndecidedAtRest`).

## The census refuses correct bodies too

**Putting the census into the finish as it stands would refuse correct
bodies that finish today.** A leaning L whose walls stand more than 2000 `Kε`
apart, right in volume, is refused by the census alone
(`work/censusread/the-census-pierce-refuses-a-grazing-edge-within-its-placement-span-of-the-boundary.md`
has the body). That row's fix, or a reading of how many such bodies the
doors build, comes before this one's.

## Proposed

- **A defect against the stated contract, at P1** since the leaning
  extrusion above: it was held at P2 until a verb built a witness.
- **The cost is H.** Running the census in `AtRestBody::validate` will
  refuse fixtures and results that finish today, as REACHHOLD measured
  at the door (175 results), and it charges every finish a census.
- The question that may need a ruling is whether "finished" should mean
  tier 3′ at the constructor, or whether the README should say tier 3,
  with tier 3′ at the doors that declare contacts.

Moved from RESTGATE to RESTFRONT on 2026-11-20, by `git mv`, when RESTGATE merged into RESTFRONT: RESTGATE held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one RESTFRONT carries.

- 2026-12-24 — **A loft's fold, once its seams are cut (LOFTMATCH, a kernel
  probe).** A 40 × 30 rectangle lofted to a radius 8 circle of four arcs,
  first joint at 45°, 10 mm apart. Uncut, tier 3 refuses it as
  `MixedDihedral`. With each strut cut by `split_edge` where its dihedral
  changes sign, it finishes, though its walls pass through each other: the
  census refuses it with `EdgeEdgeCross`, and the volume, the mesh and a
  Boolean all answer. PR 10571 decides a fold before the cut, so the loft
  will not make one. A body cut by hand, or imported cut, still can be.
  (LOFTMATCH orchestrator)

- **A boss on a slab's corner beside a 300 ε edge** (2026-12-24, SECTARMS,
  PR 10478). `review_arm_vs_reach_probes::review_tilted`, turned by 0.05
  about `x`: main refused every op at a corner's divider, and they build
  now, each volume within 3e-17 of an exact clip of the two prisms. Tier 3
  passes. Tier 3′ cannot decide `A ∖ B`
  (`BoundaryCrossesItselfUndecided`, `PieceInBand`, 6e-6 from the corner),
  nor `B ∖ A` at θ > 0 (`CensusUndecidable`, `MayOverlap`, its two solids
  touching at the corner). The bodies are right and the census undecided,
  as at the row's older pose turned by −0.05 about `y`.
