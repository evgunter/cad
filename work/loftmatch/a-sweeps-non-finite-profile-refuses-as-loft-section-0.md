---
id: a-sweeps-non-finite-profile-refuses-as-loft-section-0
kind: issue
title: a path sweep refuses in a loft's words one layer up (LoftError, and two flat SkinError arms), naming sections, slabs and section indices a sweep does not have
status: open
opened: 2026-11-29
priority: P3
cost: M
---


## Finding

**Raised by STRUT** (`strut/skin-refusals-name-their-locus`,
2026-11-29), whose unit made a path sweep's own refusals name "the
profile" (`SkinError::Profile`) rather than a loft "section 0". One
refusal of the same shape sits one layer up, in `LoftError`, outside
that unit's agreed design.

`sweep_body` (`crates/sweep/src/loft.rs`, `sweep_body_construction`)
hands its one profile to the loft's shared engine (`fn build`) as
`SectionsAtT::Swept`, whose `first_not_finite` answers `Some(0)` for a
profile holding a value that is not finite; `build` turns that into
`LoftError::SectionNotFinite { section: 0 }`, which reads "section 0
holds a value that is not finite, so it has no locus to loft. Recourse:
give the section finite values" — a loft's section index and a loft's
verb, for a sweep whose caller passed one profile and no sections. The
same check on `loft_body` names a real section and is right.

The repair has the shape STRUT's unit took for `SkinError`: the sweep's
refusal names its profile (an arm, or a wrapper, the sweep door owns),
and the loft's keeps its index.

**Confidence**: sure (read from the code; no test pins the sweep's
text).

## The whole class (widened 2026-11-30, PR 7871's review)

The non-finite profile is one site of a class: every `LoftError` the
shared engine produces for a sweep speaks of loft sections, and its
recourse tells the author to move a section they never wrote. A path
sweep's sections are its stations, which the path's carry places, so
the author's levers are the path, the station count and the profile.
Sites, in `crates/sweep/src/loft.rs` (`impl LoftError { fn write }`)
unless named:

- `LoftError::SectionNotFinite { section: 0 }` (`fn build`, :834;
  text :596): the case above.
- `LoftError::PlacementNotFinite { section }` (`fn build`, :831; text
  :601): "section {i}'s placement is not finite … give the placement
  finite values". The carry refuses a non-finite station first
  (`SkinError::StationNotFinite`, `PathCarry::place`), so this is
  reached only by a station that passes `SketchPlane::from_frame` and
  fails `build`'s `is_bounded` test; not verified either way.
- The stacking door's texts (:606–:749): `ReversedStacking`,
  `DegenerateStacking`, `PinnedCorner`, `CornerEscalated`,
  `JointEscalated`, `SectionsTouch`, `ClearanceUndecided`,
  `ClearanceFault`, `FarSectionNotForward`, `FarStackingEscalated`,
  `StackingEscalated`, all naming "loft sections {k} and {k+1}" and,
  where they have one, a recourse that moves or reorders sections.
  `DegenerateStacking` is reached in practice: 480 of the review's
  path-sweep differential cases render "loft sections 0 and 1 do not
  step along section 0's normal … move section 1 along section 0's
  normal".
- `LoftError::SectionRim` (:574, :583): "loft section {i}'s arc rim …
  loft at v-degree 2 or more", reachable from a degree-1 sweep.
- Two flat `SkinError` arms (`crates/sweep/src/skin.rs`):
  `TooFewSections` (:530, from `PathCarry::of` at `stations < 2`)
  renders "{have} sections were given … supply more sections", and
  `BadDegree` (:564, from `check_degree`) "for {k} sections", where the
  sweep's count is its stations.

Why not in PR 7871: the `SkinError` repair wraps a refusal of the
profile's own data, which needs only a locus. These sites are
refusals about the stack, and a sweep's version needs its own recourse
(add stations, smooth the path) as well as its own noun, so the fix is
a sweep wrapper or a `stations`-aware rendering of `LoftError` and its
Python tags, a design question of its own.

**2026-12-24 (tracker clean-up):** Since the 2026-11-30 widening this covers every refusal the shared engine produces for a sweep, with recourses of its own and Python tags, so M.

Moved from `work/carverest/` on 2026-12-24, when CARVEREST merged into LOFTMATCH; id and body unchanged.
