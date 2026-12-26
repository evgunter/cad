---
id: a-cut-a-few-eps-from-a-lofts-knot-refuses-on-the-sliver-span
kind: issue
title: A cut a few eps from a loft's knot refuses: the sliver of a knot span it leaves is read as a length in band
status: closed
opened: 2026-12-24
priority: P0
cost: E
closed: 2026-12-24
---

The loft is a square barrel: half-widths 1, 1.4, 1.4, 1 at z = 0, 1, 2, 3,
v-degree 2 (`sweep::loft_body`). Four stations at degree 2 put its one
inner knot at the middle, z = 1.5. Cut by the plane z = 1.5 ± ε
or ± 3 ε, at ε 1e-6, the split and the boolean refuse alike:
`CrossingInsertion { source: DescriptionUncertified { Escalated { check:
Transversality } } }`, whose decision is `ContactRead::RowSpan` with a
margin of 1.04e-6 and 3.13e-6. The plane at the knot splits, and planes
1e-3 from it build. A loft of six stations refuses in the same way 1 and 3 ε
from its middle knot. One whose knot is elsewhere builds at the same
heights.

**Trace.** A child of the corner edge starts or ends 1 to 3 ε from the
knot. `geom_brep::contact::spans_within` decides which knot spans of the
walls' shared row the edge is read over. It leaves out a span the edge runs
less than the band into, and escalates where that length is in the band's
gap. So a knot, which is no feature of the shape, refuses a cut beside it.

**The way.** The two answers there are both sound: a span left out is one
too short to read, and a span kept is read on the part of it that the edge
covers. A length in the gap is long enough for its rows, so it can be kept,
and the same goes for the part of a span outside the edge. To be checked
against the reason the escalation was put there.

Rows owed: with [the edge that starts in a sliver](an-edge-that-starts-in-a-sliver-of-a-knot-span-refuses-floor.md).

**Closed.** The reader decides that the edge runs past the band along the
row, and chooses which stretches at its ends to read (`contact.rs`, `kept`;
flag F63). A cut 3 to 9 ε from this barrel's knot still refuses, at a later
stage that has nothing to do with the knot: it is the barrel's widest place
(`a-divider-the-star-picks-itself-refuses-where-it-lies-a-few-eps-off-the-plane`).
