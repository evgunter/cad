---
id: two-faces-on-one-cylinder-are-read-at-each-whole-turn-between-them
kind: issue
title: Two faces on one cylinder, one of which goes round it more than once, are read at one shift
status: open
opened: 2026-12-27
priority: P2
cost: M
refs: [a-helix-edge-is-stated-as-a-helix]
---

Whether two faces on one cylinder share an area
(`topo::chart_region::glued_pair_overlap`) is read in one lift of the
cylinder's angle. A thread's crest goes round it by all its turns, so:

- the gate at `seam_gate` refuses any pair whose vertices do not lie in one
  period, which is every pair with a crest of a turn or more;
- before that, the helix's image is `Projected` and is refused as
  `NonPlanarTrim`.

Both refuse, and nothing is answered wrongly. What reaches them is the check
of a seated pair; no Boolean of the crest's trial did.

**What serves it is a set of shifts for the pair**, and neither a number of
periods for each face nor for each boundary: the two are read at every whole
number of turns at which their windows come together. They share an area if
any shift says so, and are apart only if all do. One shift alone can say
"apart" of a crest of three turns in a bore while another says "shared".

A trial built it in about 40 lines, reading the helix as straight. At 3 and at
20 turns, both hands and either order, it gave no wrong answer. Where outlines
share a boundary or a corner it says `TouchingBoundary`, as the module does
for any cylinder. The path for two faces on one surface record was not taken
through the shifts.

It needs the helix edge's image to be known as straight, by
`a-helix-edge-is-stated-as-a-helix` or by a proved distance from the line.
