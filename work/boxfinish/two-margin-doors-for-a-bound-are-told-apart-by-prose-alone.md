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

Split from
[the reading at both ends](a-reading-at-both-ends-of-its-reach-is-spelled-in-six-places.md),
found by PR 11007's review.
