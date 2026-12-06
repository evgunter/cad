---
id: segment-curve-takes-a-section-index-only-to-fill-an-error-payload
kind: issue
title: segment_curve's section index exists only to fill an error payload and is the first line a sweep caller writes
status: closed
opened: 2026-09-15
priority: P1
cost: M
closed: 2026-11-29
pr: 7871
branch: strut/skin-refusals-name-their-locus
---

## Finding

**Raised by SCALAR's `S393` fix pass** (2026-09-15), from the demo
tour, which is the library's usage oracle (`memories/demo-purpose.md`).

`sweep::skin::segment_curve(section: usize, seg, place)` is the public
door that turns one authored sketch segment into a world-space
`NurbsCurve3`. Its first argument is a SECTION INDEX, and the body uses
it for exactly one thing: filling `SkinError::DegenerateSection {
section, what }`. Nothing about the curve depends on it.

That is invisible to a caller inside the loft, which has a section
index to hand. It is not invisible to a caller OUTSIDE one: the tour's
sweep cell converts a single arc into a path and has to open with
`segment_curve(0, …)` — a zero that means "there is no section here",
written as though it named one. It is the first line of the first
sweep a user writes, and it asks them to supply a coordinate in a
structure they are not building.

Shapes that would fix it, none of them decided here: the payload could
carry the segment's own description instead of an index; the index
could move to the caller that has one (the loft's loop wrapping the
call, adding the index to the refusal it already maps); or the door
could take an `Option<usize>` and say so.

**Where**: `crates/sweep/src/skin.rs`, `segment_curve` (~280) and
`SkinError::DegenerateSection`; the outside caller is
`demos/tour/src/skinned.rs`'s sweep cell.

**Confidence**: sure (the argument's only use is the payload).

**Verdict:**

## Decided

`sweep::skin::segment_curve(seg, place)` takes no section index and
refuses `SegmentError { Degenerate { what }, ArcSweepUndecided { which,
margin }, Structure(..) }`, whose words name no loft. A refusal about
one profile alone is a `SectionError { Profile(ProfileError), Empty,
Segment(SegmentError) }`, naming no index. `SkinError` keeps its
refusals across sections flat and wraps a profile's refusal in exactly
one of two arms, each produced only by the door that knows the locus:
`SkinError::Section { section, source }` by the loft doors
(`loft_geometry`, `loft_body`, `loft_profiles`), and
`SkinError::Profile(source)` by the path-sweep doors (`sweep_geometry`,
`sweep_body`).

Each door owns the stage that knows its locus. The loft validates and
converts per section (`skin::loft_curves`). The path sweep validates its
one profile once (validation is 2-D: `ValidatedProfile::on_plane`),
converts each segment once in sketch coordinates and places the curves
per station by an affine map of their control points
(`skin::swept_curves`), because no decision of `segment_curve` reads its
placement. Both hand converted curves to the shared compatibility and
skinning stages, and no door relabels a refusal after the fact. Designed
by two designers and adopted by the orchestrator; it contradicts no
ratified text.

## Closed

Closed by PR 7871 (`strut/skin-refusals-name-their-locus`). The tour,
`test_support::elbow_path` and the STEP elbow probe call
`segment_curve(seg, place)`. The first real producer rows pin
`SkinError::Section { section: 1, .. }` from a loft at `Interval` and
`SkinError::Profile(..)` from a path sweep. Findings filed alongside:
`work/pydoor/a-sweep-path-is-borrowed-from-a-closed-loop.md`,
`work/inlane/segment-curve-refuses-a-line-whose-chord-only-reaches-zero-as-degenerate.md`,
`work/carverest/a-sweeps-non-finite-profile-refuses-as-loft-section-0.md`.
