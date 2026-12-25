---
id: a-found-meetings-ring-charges-a-pair-held-at-an-end-for-places-past-it
kind: issue
title: Over a box, a found meeting's ring charges a pair held at a span's end for places past that end, and refuses boxes whose members all agree
status: open
opened: 2026-12-25
priority: P2
---

## What is so

Over a box, `Found::answers_for` (`crates/geom-brep/src/curve_pair.rs`) takes a
polished pair for the found meeting whose ring it is in only where the ring
holds every place that a member's pair can lie. How far that is comes from
`Along::strays` (`crates/geom-brep/src/curve_pair/polish.rs`), the bound of
`Along::beside`. It bounds the closest pair of the two whole **carriers**. Where
the pair is held at a span's end, the carriers' own closest pair can lie past
that end, where no pair of the spans is, and the ring is charged for it. So the
box is left open, though every member's pair is held at the same end.

## What it costs

Lines that end on an ellipse at a shallow angle, one quantity boxed, 1,399
poses (generator seed 23): 6,870 boxes close, and 312 more would without the
charge. Of those 312:

| | boxes |
|---|---|
| all 17 members asked give the box's answer with nothing open | 296 |
| a member leaves something open | 4 |
| a member refuses, so the charge is right | 12 |

None is held by the rule that a distance nothing bounds leaves the ring open.
The draw is aimed at this place. Ordinary draws close as many boxes with the
charge as without it. No document is known to be refused by it.

## Owed

A bound for a pair held at an end of a span that charges only for pairs of the
spans. The one-sided window (`Along::one_sided`) reads such a pair already, from
the half-tangents into the spans, and may give it.

**Closes when** the draw above closes the 296 and still none of the 12. The
instrument is `draws_of_ends_on_a_conic` on the branch `attempts/meet-oracle`.
