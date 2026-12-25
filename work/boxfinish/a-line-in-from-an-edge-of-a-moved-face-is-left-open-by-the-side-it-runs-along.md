---
id: a-line-in-from-an-edge-of-a-moved-face-is-left-open-by-the-side-it-runs-along
kind: issue
title: A line in from an edge of a moved face is left open by the side it runs along
status: open
opened: 2026-12-25
priority: P2
cost: E
---

`stands::across_edges` proposes points inside a face from where the line in from
each edge meets the other edges. In a square that a parameter slides or turns,
the line in from one side runs along the next at every member. The sine between
them is an identity's zero, but its enclosure over a box is no exact zero, so
the meeting is unbounded and is left undecided. At `f64` it is no number, and proposes nothing. The
search is then left open where it need not be: a leaf that the search's answer
hangs on splits without end.

**No document is known to reach it.** The search comes to these lines only where
no centroid of three corners and no middle of two is certified inside the face.
Turned plates with a hole, cut by a slab (angle 0 and 0.3, turning and sliding
by ± 1e-3 and ± 1e-5), certify in one leaf without reaching them. A reading of
the sine itself, in the symbols, closes it; one was built and taken out again
as nothing needed it (24e944ff0b, `StandsRead::AcrossParallel`, with rows).

**Done when** a document reaches it and certifies, or the search has a point for
such a face that needs no such line.
