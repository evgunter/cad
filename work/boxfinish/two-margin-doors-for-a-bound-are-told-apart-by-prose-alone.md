---
id: two-margin-doors-for-a-bound-are-told-apart-by-prose-alone
kind: issue
title: A bound that may only shrink with the box and one that may move either way enter a margin by two doors told apart by prose, so the wrong one compiles and ends a leaf that a split would decide
status: open
opened: 2026-12-25
priority: P1
cost: M
---

`Margin::less` takes a bound that a smaller box may only shrink, down to zero.
`Margin::less_unsettled` takes one that a smaller box may move either way
(`crates/geom-core/src/predicate.rs`). Only the first can end a leaf as a
sliver (ERROR-DESIGN E6). Both take an `f64`, and only the prose of each says
which to call. A caller that takes the first for a bound that can grow
compiles, and refuses for good a leaf that a split would decide.

The shape agreed with the orchestrator: a bare `f64` is a bound that may move
either way, and nothing under it is final. To be final, a bound says by its
type that it only shrinks or stands still: `solved::Reach`, `BandWidth`, and
one new type for a pad that only shrinks, made by a door that takes a reason.

**Done** when the two doors take bounds that a type tells apart, and each
caller of `Margin::less` has been read for which it holds.

**Taken with it, since they shape the same doors** (PR 11211's review):

- `Margin::of_one_sign`, `TwoEnds::less` and `TwoEnds::reaching` are one
  skeleton, and finality is said twice in it. It is said once.
- One sign against the rest has four spellings: `k_stats::decide_past`,
  `decide_miss`, `decide_whether_negative` with its mirror, and
  `census::enclosure_reading`. There is one, or a reason for each.
- The names. A door that reads a reach says so, and `decide_positive` (a gate)
  and `decide_whether_positive` (a question) are one word apart.
- A place with no reach is handled in one place, and not at each door.
- `of_one_sign` hands on a `Decided` of `Zero` beside a margin past the band,
  which no classification reads.

Split from
[the reading at both ends](a-reading-at-both-ends-of-its-reach-is-spelled-in-six-places.md),
found by PR 11007's review.

## Read 2026-12-26 (nothing run)

Which callers hold which? A text search of `crates/*/src`, test rows left out, for `.less(` with an
`f64` on a `Margin` finds these, so not a list proved whole:

- `SectionChoice::held_past` (`crates/geom-brep/src/pair_section.rs`): `band.escalate()`, a constant.
- `not_passed_by` (`crates/geom/src/curves/on_carrier.rs`): `band.zero()`, a constant.
- `Margin::less_reach` and `Margin::plus_reach` (`crates/geom-core/src/predicate.rs`): a `Reach`.

`Margin::less_unsettled` has one caller, in `crates/topo/src/boolean/ops/interior_cuts.rs`.
None of these holds a bare `f64` that can grow. What this search did not read is `TwoEnds::less`,
`TwoEnds::reaching`, `Margin::of_one_sign`, and any margin built through a helper of another name.
