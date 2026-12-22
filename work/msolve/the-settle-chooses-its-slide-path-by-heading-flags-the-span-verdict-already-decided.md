---
id: the-settle-chooses-its-slide-path-by-heading-flags-the-span-verdict-already-decided
kind: issue
title: The settle discards the Span it decides and picks dot path or sum path by by_dots, while the read-back reads by the Span: a frame set with the mated-direction slide is summed by one and dotted by the other
status: open
opened: 2026-12-20
priority: P2
cost: E
---


Found by the review of PR 9624 (`msolve/one-slides-span-decision`).

## What

`mate::value::settle` (`crates/editor-core/src/mate/value.rs`) decides
the slides' span once, before the spin, by `Chart::span`, and keeps
only whether it is `Some`. After the spin it picks how to take the
copy's part in what the mate leaves by `by_dots(&heads)`: dot products
where every `Heading.frame` is set (or one direction), else the sum
less `Chart::part_left`. The read-back (`read_back`, via
`coordinates`) reads by the `Span` itself: dot products for
`Span::Lone` and `Span::Frame`.

The two choices differ for a frame set that includes the slide along
the mated direction (`Coord::Slide(None)` where `n` is a target axis):
`Chart::span` answers `Span::Frame` (its carried axis is
`Chart::aligned`), but its heading is `about` with `frame: false`, so
`by_dots` is false and the settle sums, while the read-back takes dot
products. Both are exact for orthonormal axes in exact arithmetic; at
`f64` or a box scalar they round differently. Where `T::spins_by_frames()`
and `chart.aligned` is set, the settle's closed-form frame branch takes
the set first, so the mismatch is the `f64` witness lane (and any lane
that branch declines).

`Heading.frame` is then subsumed by `Span::Frame`: the flag restates
per heading what the verdict decides for the set.

## Owed

Carry the `Span` from the verdict into the post-spin choice (dot
products for `Lone` and `Frame`, the sum otherwise) and retire
`Heading.frame` and `by_dots`. This may move the placed bits of
frame sets with the mated-direction slide at `f64`; check the corpus
bit pins (`edit_placement_corpus_bits`) and say in the PR what moved
and why the new bits are right.
