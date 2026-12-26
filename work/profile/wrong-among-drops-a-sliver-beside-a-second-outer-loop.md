---
id: wrong-among-drops-a-sliver-beside-a-second-outer-loop
kind: issue
title: wrong_among answers None for a closed sliver loop when the closed loops include a second outer one
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P4
cost: E
---



## Finding

`ConstructedProfile::wrong_among` (`crates/profile/src/validate.rs:2381`)
answers "what refuses these loops whatever their profile's others
become". It is `validate`'s first refusal, kept where
`ProfileError::stands_with_more_loops` (`:868`) holds. That function
says that `SliverLoop` stands, and that `MultipleOuterLoops` alone does
not.

`validate_loops` returns `MultipleOuterLoops` (`:2246`) before
`canonicalize_loop` reads any loop's orientation, which is what raises
`SliverLoop` (`:3027`), and an escalation of `Gate::LoopOrientation`
(`:3023`). So where the closed loops include two outer ones, and one of
them is a sliver, the first refusal is the one that does not stand, and
`wrong_among` answers `None`. The comment at `:2236` orders the depth
refusal before the outer count for this very reason. The orientation
read was left after it.

Both callers then report only the unfinished loop: evaluation
(`crates/editor-core/src/eval/wire.rs:2224`) and the sketch preview
(`crates/viewer/src/sketch.rs:2327`). The sliver is reported once every
loop is closed and a loop is drawn round them, or not until then.

## The input

Found by tracing the code, not run. Two closed loops and one unfinished:
the triangle of `a_loop_whose_coordinates_state_no_area_refuses`
(`crates/profile/tests/a_thin_loop_is_read_by_its_gaps.rs:397`), which
alone answers `SliverLoop`, and a unit square at the origin, apart from
it. Not checked: that the pair reaches the outer count without an
earlier escalation at those coordinates.

The effect is small. The only sliver that a row pins has coordinates
about 10⁶ m out at ε = 1e-12, and no geometry is built wrongly.

## The fix

Decide each loop's orientation before the outer count, where nothing
recorded it, and hand the sign to `canonicalize_loop`. A finished
profile with both faults then names the sliver first. Add a row: the two
loops above through `wrong_among` answer `SliverLoop`, numbered by `at`.

## Closed

A second outer loop is a second region and no refusal (NEWVERBS,
`a-word-sketched-as-one-profile-refuses-multiple-outer-loops`), so
nothing comes before the sliver, and `wrong_among` answers `validate`'s
refusal, renumbered. `stands_with_more_loops` is gone with the refusal
that did not stand. The row that this asks for is
`a_thin_loop_is_read_by_its_gaps::a_sliver_beside_another_region_is_the_refusal`,
read at `Profile::validate`.
