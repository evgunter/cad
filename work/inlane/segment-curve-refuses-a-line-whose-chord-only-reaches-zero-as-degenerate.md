---
id: segment-curve-refuses-a-line-whose-chord-only-reaches-zero-as-degenerate
kind: issue
title: segment_curve refuses a line whose chord bracket only reaches zero as Degenerate, a verdict where the arc branch says undecided
status: open
opened: 2026-11-29
priority: P3
cost: E
---


## Finding

**Raised by STRUT** (`strut/skin-refusals-name-their-locus`,
2026-11-29), re-checked after that branch split `segment_curve`'s
refusals into `SegmentError`.

`sweep::segment_curve` (`crates/sweep/src/skin.rs`, `segment_curve`
~698) separates, for an ARC, a sweep degenerate for every member
(`SegmentError::Degenerate`) from one some members break
(`SegmentError::ArcSweepUndecided`, with the bracket's margin): `[0, 0]`
is degenerate and `[-0.1, 0.2]` is `NonZero` undecided. Two of its
checks do not:

- the LINE branch (~712): `if !a.distance(b).structure_positive()`
  refuses `Degenerate { what: "zero-length chord" }`. At `Interval` a
  chord bracket `[0, 0.1]` is not `structure_positive` (it reaches zero),
  so a line most of whose members are a tenth long reads as degenerate
  for all of them;
- the arc's RIM check (~815): `!rim.structure_positive()` refuses
  `Degenerate { what: "arc start is not a finite, positive distance from
  its centre" }` for a radius bracket that only reaches zero.

Each is a refusal reading as a verdict, against DESIGN
`[tolerance.typed-failure]` ("A typed refusal is never read as a
verdict"): the payload says the segment IS degenerate where only some
members are. The arc branch's own shape is the repair — degenerate
where the bracket's top is zero, undecided with `MarginDiag::enclosure`
where it straddles — but a line has no `ArcSweepDecision` to name, so
it wants an arm (or a decision enum covering the chord and the rim)
that `SegmentError`'s closed set does not have yet; that is why it was
not fixed on the branch that found it.

Reachability: a loft or sweep validates every section first
(`profile::validate`'s banded `vertex_separation`), which refuses such a
chord before conversion in most boxes; `segment_curve` is also public
(`sweep::segment_curve`), where nothing validates first.

**Confidence**: sure for the reading; the reach through the loft doors
is unmeasured.
