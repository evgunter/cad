---
id: a-constructed-loop-keeps-its-directions-beside-its-segments
kind: issue
title: ProfileLoop keeps a direction beside each segment's kind, in step by checks and by hand across reversal; for a constructed loop that is an invariant a type would hold
status: closed
opened: 2026-11-22
priority: P1
cost: M
branch: boxfinish/constructed-loop
closed: 2026-12-12
pr: 8472
---


Found by PR 7384's review (2026-11-22). That PR moved a validated
segment's directions into its kind's arm (`SegmentKind::Line { director }`,
`SegmentKind::Arc { radials }`), so the validated form cannot pair a
line with radials. One layer up the same shape survives:
`profile::ProfileLoop { segments: Vec<Segment>, directions:
Vec<Option<SegmentDirections>> }` keeps a direction beside each kind, in
step by `seg::directions_match_kind` (a construction owes its kind),
`seg::check_directions`' `RecordedDirection::Kind` arm (a table), and by
hand across reversal (`ProfileLoop::reversed`, `SegmentDirections::reversed`).

For a table that is an input check: a table can be written the wrong
way round, and validation refuses it typed. For a `ConstructedLoop`
(the verbs' own output) it is an invariant, and a type would hold it: a
constructed segment carrying its directions in the arm of its kind,
as the validated one now does.

A design question now with designers will reshape the same record:
what a recorded direction is as a type
(`work/boxfinish/a-recorded-direction-claims-a-unit-and-is-held-as-two-numbers.md`).
Take this row after it, or with it.

**One more of the class, from PR 7384's second review**: the loft's
clearance record `sweep::loft::stacking::Piece`
(`crates/sweep/src/loft/stacking.rs:240`) keeps `line: bool` beside the
placed `carrier: Curve3<T>`, the bool read off the segment's kind
(line 288) and the carrier off the same segment, so the two can be
written to disagree. The carrier's own class is the one fact; the bool
is a second copy of it.

**Evidence from the signed-radius unit's review (PR 7686, 2026-11-29):
the fixture door can store a poisoned radius.** `profile::lower_to`
(test-only, the fixture door's lowering) must stay total, so on a bulge
whose sign does not read (one boxed across zero, or poison) it stores
the chord's carrier with a poisoned radius, which validation then
refuses typed. Between the two the loop holds an arc that is no arc:
`segments()` and `map_scalar` read the poisoned radius before
validation runs. DESIGN's `[unrepresentable]` asks that such a state
not be constructible; a loop type that kept what its door decided
beside its segments would have somewhere to hold "this leg has no
arc" other than a NaN. Test-only today (P3).

**Evidence from PR 8364's review (unit-vec2, 2026-12-05).** That PR
made a table carry no directions, and holds it twice:
`ConstructedLoop::into_loop` strips them (`ProfileLoop::without_directions`)
and `canonicalize_loop` reads none under `Consistency::Decide`, while
`ProfileLoop` can still hold them (its `directions` field, filled by
`from_directed_chain`). `ProfileLoop::directions()` is public and
answers all-`None` for every loop a user can hold as a table: only a
`ConstructedLoop`'s inner loop (reached by `Deref` or `as_loop`)
carries any. A constructed segment carrying its directions in the arm
of its kind would retire both holds and the accessor. The
`RecordedDirection::Kind` arm this row cites is gone: a constructed
loop's directions-of-its-own-kind is a `debug_assert!` in
`validate::build_loop_segs` (`seg::directions_match_kind`).
