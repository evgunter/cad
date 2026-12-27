---
id: a-box-of-no-width-names-a-search-that-its-witness-answered-past
kind: issue
title: A face search refused on no margin is on the record of a box of no width and not on its witness's, so no split settles the leaf
status: open
opened: 2026-12-27
priority: P2
cost: M
---

**By reading, found by the review of PR 11784. No document is known.** A node whose inputs a leaf
does not move is replayed over a box of no width. Where check 10 searches a face for a point there and
refuses one on no margin (a spline edge whose pieces run out), another face may read the side:

- at `f64` that face answers past the search, since a point has no other member, and nothing is left;
- at `Interval` the ladder stays undecided at every width, zero too, and names the rung
  (`agreeing_rungs`, left unread; `stands::ladder_agreeing`).

So the leaf's record holds what its witness's does not, the drive splits it, and no split narrows a
box that has no width. ERROR-DESIGN's E6 has such a replay record what the witness recorded. It is
so of any kept rung of `geom_core::ladder::climb_agreeing`, and not of this one alone.

**What might cure it**: the drive's rule that a node whose inputs do not vary is one build at every
member, being built for the questions left open. As it was described, by reading and not run, it covers
a node that the leaf moves not at all. It does not cover one whose inputs move while this shell and
its neighbour stand still: that replay has a width, and this search has none.

**Done when** a leaf is not split for a reading that is the same at every width, or a drive that
splits for one is found and costs a certificate.
