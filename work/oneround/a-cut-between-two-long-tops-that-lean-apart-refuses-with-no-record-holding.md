---
id: a-cut-between-two-long-tops-that-lean-apart-refuses-with-no-record-holding
kind: issue
title: A cut between two long tops that lean apart refuses with no record holding: the door chains them through a tool face that touches each along an edge only
status: open
opened: 2026-12-05
priority: P1
cost: M
design: true
refs: [8330, 8351]
---


Found by a review of PR 8330 on 2026-12-05 and measured by the lane building `one-record-per-set-of-faces-is-built` (stage 1). It is a class of valid bodies the rule newly refuses: Ev's condition on PR 7140 sends it to Ev before the unit lands. The question it raises (what ends on one record at the door, and whether a pair whose faces only touch chains) is PR 8351's, with Ev. `design: true` until that PR is answered.

## The body

- **A:** three solids united:
  - a slab x in [-50, 1], y in [0, 1], z from -1 to a top A1 leaning 0.3 eps per unit (z = 3e-10 * x at eps 1e-9);
  - a wall [1, 2] x [0, 1] x [-1, 1];
  - a level slab x in [2, 53] with its top A11 at z = 0.
- **B:** the block [1, 2] x [0, 1] x [0, 1], the wall's top half. Its bottom B2 lies inside the wall, and touches A1 along x = 1 and A11 along x = 2, edges only.
- Row: `one_record_per_set_probes::a_cut_between_two_long_tops_that_lean_apart_refuses_with_no_record_holding` (topo), which pins what the head does.

## Base (`877b48a052`) and head (PR 8330)

**Base:** all six ops build, tier 3 green: A ∪ B 10 faces, volume 104; A ∖ B 7 faces, 103; A ∩ B 6, 1; B ∪ A and B ∩ A build; B ∖ A is empty.
- The base glues six pairs: (A3, B3), (A5, B5), (A8, B1), (A9, B4), (A12, B6) sharing area, and (A11, B2) Rest on the edge contact. It does not glue (A1, B2): its pair reading took a ball round both faces, and the 50-long leaning top falls outside it.
- In A ∖ B, the pit floor merges with A11 onto A11's record. In A ∩ B, the bottom is B2's region on A11's record.

**Head:** all six refuse `NoRecordHolds { faces: [[A1, A11], [B2]], undecided: true }`.
- The door holds seven pairs: the same five that share area, plus (A1, B2) and (A11, B2), each edge-only.
- B2 reads Zero against each long top's record over itself, so both pairs are held and chain through B2. The two tops part by 1.5e-8 at x = -50, so no candidate holds both.

**What `glued_pair_overlap` says** (premise Decided):
- (A1, B2): `Err(CarrierTilt)`.
- (A11, B2): `Err(TouchingBoundary)`.
- The five area pairs: `Ok(PositiveArea)`.

**The reviewer's battery** (`walled_and_family_battery`, group `review_probe_walled`): 33 of 310 results cross from built to refused.
- All 33 are at length 50: 15 with the exact tool and 18 with a tool wider in y and z only, whose bottom still meets each top along an edge in x. None shares area with a top.
- The tool that does share area (x from 0.5) refuses at every leaning pose on base and head alike.
- 32 results cross the other way, refused on base and built on head. All are at length 1, where the base refused `OneRecordUncertified` or escalated at CornerBound or VertexOnFace.

## An experiment, not committed: chain only pairs whose overlap is definitely positive

- **The walled body:** A ∪ B, A ∩ B, B ∪ A and B ∩ A build, and B ∖ A is empty. A ∖ B refuses `OutputRunOnRecords` (the pit floor on B2's record beside A11): the Boolean's one-key output merge, decision 2 of PR 8351.
- **Building A itself refuses the same way:** the slab's and the wall's bottoms share only an edge.
- **topo and sweep `ci` sets:** 162 of 7788 red. By first refusal:
  - 74 `OutputRunOnRecords`;
  - 44 `CurvedPierceUnsupported`, curved pairs the overlap door has no area answer for;
  - 34 escalations at CornerBound or CornerCrossing;
  - 10 assertions.

## Related

- `the-glue-doors-pairs-come-from-box-overlap-so-what-is-held-depends-on-the-frame` (the same chaining, frame-dependent).
- `an-edge-between-near-parallel-records-stores-the-intersection-of-a-pair-whose-line-runs-elsewhere` (the base's A ∖ B of this body).
- `no-record-holds-undecided-names-no-lever`.
