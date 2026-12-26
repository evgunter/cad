---
id: reach-readme-says-no-vouched-length-but-two-variants-are-one
kind: issue
title: geom-core README says a Reach is never built from a length a caller vouches for, but Reach::Measured and Reach::Face are
status: open
opened: 2026-11-14
priority: P2
cost: M
---

`crates/geom-core/README.md`, "Float rounding", the consumed-extent bullet, says `geom_brep::Reach` is "built only from the geometry consumed … never from a length a caller vouches for". But two variants in `crates/geom-brep/src/extent.rs` are built exactly from such lengths:
- `Reach::Measured` holds a caller's measured length, built through `of_frame`;
- `Reach::Face` holds a caller's `at` and `across`, built through `of_face`. From these `turn_lever` and `hinge_lever` are derived.

Either the text or the variants is wrong. If the variants are wrong, the destination is the one the `foot_on` fork (`a-reachs-pivot-is-chosen-per-kind`, `[ev]` PR 6968) takes for edges: the reach holds its region as a cover. A face reach would need its own derivation of the hinge and turn levers.

Both designers on that fork raised this independently, as off-question.

## Added 2026-11-19 (ONEROUND `oneround/lever-doors`)

- `Reach::of_frame` no longer takes lengths. It takes the wall surface and reads its radius through `curvature_lever_arm`; the one production caller (`boolean::join`, `FrameExtent::Radii`) hands its cylinder. `Reach::Measured` still stores that length, so the variant is unchanged.
- `Reach::of_face` is untouched: still `(at, (below, above), across)`. `scripts/gates/lever-doors.sh` now pins its three production callers (`topo::cover::cone_face_reach`, `boolean::join::surface_pair_reach`, `chord_join::wall_face_section`), so a fourth is red.
- `hinge_lever`, `turn_lever`, `ruled_lever` and `generator_lever` are crate-private to geom-brep and pinned at their callers in `intersect.rs`.

## Added 2026-12-04 (ONEROUND, from the claim-types designers)

- **The row is wider than its two variants.** The bullet says the consumed extent "is one type". Besides `Reach::Measured` and `Reach::Face`, three more shapes hold an extent and are not that type: `geom_brep::carrier_eq::ConsumedExtent`, `topo::boolean::carrier_pair::PairExtent` and `topo::splitting::parallel_face::FaceReach` (with `ScopeRegion`, `LeverBounds` and `ReachBounds` beside them). Both designers of PR 8239 put folding them into the one type OUT of that recommendation, as this row's work: each goes when its own sites convert onto the claims. No false claim follows from leaving them meanwhile (the claims' doors take only the one type). One place to watch: `GluedPairs` stores a ball-only `PairExtent` measured at rest and `boolean::insert` reads it mid-operation for `tangent_locus`; those rows are claims about every point, so a ball serves, and a reader there that needed a known point would be stranded.
- **The 2026-11-19 line above is stale:** `Reach::of_frame` has no production caller on `origin/oneround/ev-definite-sign` (`f57f3e0907`; grepped: every `of_frame(` outside `extent.rs` is `ConicArc::of_frame` or a test).

- 2026-12-18 (`sectcone/plane-cone-on-the-value`): `boolean::join::surface_pair_reach`
  is deleted, so `Reach::of_face` has one production caller fewer.

## Read 2026-12-26 (nothing run)

- `Reach::of_frame` has no caller on current main (only the module doc of
  `crates/geom-brep/src/extent.rs` names it), and `FrameExtent` is gone. The
  other way to build `Reach::Measured` is `Reach::fixture`, which is behind
  `cfg(any(test, feature = "test-support"))`. So no production code builds that
  variant: its half of this row is a deletion plus a new home for the fixture.
- `Reach::of_face` has two production callers:
  `topo::cover::cone_face_reach` and `chord_join::plane_wall_case`
  (the row's `wall_face_section` is a name the tree no longer has). The
  first takes both of its lengths from the face's cover (`range_along` and
  `ExtentBall::of_cover_from`). The second hands on a reach its caller read.
  So the lengths are derived from the consumed geometry at the call, and what
  the README's sentence misses is that the type's door takes any numbers.
