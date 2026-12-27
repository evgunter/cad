---
id: a-near-full-arc-of-a-far-centre-reads-a-crossing-clear-one-way-round
kind: issue
title: At the least tolerance, a near-full arc of radius 1e5 m that another arc crosses reads clear one way round and a touch the other
status: closed
opened: 2026-12-25
closed: 2026-12-27
priority: P2
cost: M
---

Found by PR 11024's search and present before it: main at that PR's merge base
answers alike. At ε = 1.37e-12 `validate::judge_pair` reads this pair **clear**
with the second arc named first, and a touch with the first:

- from `(1.702293297013655, 0.45609505075663614)` to `(-1.6186227772633108,
  0.5743570428608096)`, turning `0.7729413216002219`;
- from `(-1.2482624608742188, 0.45609505075526613)` to `(1.702293047068455,
  0.45609505075526613)`, turning `6.283165796041468`, whose radius is 2.1e5 m.

They cross past Kε inside both, by a 50-digit reading. No screen of the pair
shows it clear: the carriers' crossings are read against the two spans
(`seg::arc_arc_carriers`, `candidates`, `end_touches`), uncharged. The span's
apex is made on the chord, and near a full turn its rounding is the radius's
over `cos(Δθ/4)` (`seg::span_excludes` states it and charges it, for the
screens alone).

Both arcs' ends lie in the session box; the centre does not. The same reading at
radii inside the box was not seen to part, in 6 million pairs. Of 4.5 million
pairs of loops of two to four at that ε, 256 part by order, among them pairs
that read a crossing one way round and a touch the other: every one has an arc
of radius 2.8e4 m or more.

**Done** when no pair reads clear that crosses past the band, whatever its
radius, or such an arc refuses by name.

## Closed 2026-12-27

An arc whose radius is past what the run's tolerance reads refuses by name
(`ProfileError::ArcPastRoundingReach`, `seg::length_within_reach`): 1,002 m at
the least ε, so this pair's 2.1e5 m arc is refused, and so is every arc of
2.8e4 m or more. Inside the bound, 400,000 pairs were read in eight orders
each, near-full arcs of radii at the bound among them, against a 40-digit
reading: no pair crossing past 10ε read clear, and none read clear one way
round and a meeting another. The orders still part in 47 pairs, in which kind
of meeting they name or in leaving one undecided.
