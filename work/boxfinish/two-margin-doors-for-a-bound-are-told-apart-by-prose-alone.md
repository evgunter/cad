---
id: two-margin-doors-for-a-bound-are-told-apart-by-prose-alone
kind: issue
title: A bound that may only shrink with the box and one that may move either way enter a margin by two doors told apart by prose, so the wrong one compiles and ends a leaf that a split would decide
status: closed
closed: 2026-12-25
branch: boxfinish/a-bound-that-can-be-final-says-so-by-its-type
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

## Closed

There is one door for a bare `f64`, `Margin::less`, and nothing under it is
final. `less_unsettled` is gone. A `Reach` is the only bound that can end a
leaf, by its own doors.

**No type for a pad, and no door for a band's width**: nobody needs one. Every
caller of `Margin::less` outside tests was read for whether its refusal can be
final:

- `props::settle`'s volume claims are read against `Band::enclosure_sign`, in
  whose band no enclosure of a volume lies. A leaf is never ended there.
- `pair_section::SectionChoice::held_past` and `on_carrier`'s `farther` steer
  off the record, and a pick has no refusal.
- `interior_cuts::height_against_tube` reads a position, and was on
  `less_unsettled`.

The first bound that shrinks and has to end a leaf brings its type with it.
