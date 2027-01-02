---
id: the-census-of-a-screws-body-searches-its-walls-and-gives-up
kind: issue
title: The census of a threaded body searches its walls' cells, and gives up on about ten turns or on a cut within a hair of the crest
status: open
opened: 2026-12-28
priority: P2
cost: M
---

Left here when `embedgate/the-self-crossing-check-reads-a-screw-wall-turn-by-turn`
moved to EMBEDGATE, which has built its half: the embedding question's
(`topo::screw_faces`).

**`validate_pseudomanifold` gives up on long threads and springs.** Its search of a
wall's cells returns `CensusUnsupported` for `Exhausted` on a rod of 10 turns
and a spring of 20, and on a bar of one turn whose turns stand 40 ε apart:
it reports that it gave up, and no contact. It has to answer these too. At
ε 1e-6 it also escalates (`CensusEscalated`, the pair's gap) for a rim and a
strut that leave one corner: they part by no more than the screw climbs, 2°
on that bar, so the first stretch from the corner is within the band.

**It is also undecided on a short thread turned or bored within a hair of its
crest or its root.** Of 525 random cuts by a cylinder about the axis, 15 made
a body whose volume, count and mesh were right and whose census answered
`Exhausted` (a radius within about 0.1 µm of the crest's or the root's, the tool
ending inside the thread) or `CensusUndecidable` (a cylinder 0.05 to 2 µm clear
of a round wire, or a twisted bar left in several pieces). What is left of the
flank there is a strip as thin as the hair, all the way round, beside a
cylinder that it leaves at no angle to speak of. The section answers these as it
does the rest.

**What there is to call.** `topo::screw_faces::stand_apart` answers whether two
finished walls of one screw meet off what they share, or one meets itself, by no
search. It is private to `topo`, as the census is.

**Long threads are answered now** (2027-01-02), on main at `e5ff1672a73`: a
rod and a spring of 1, 2, 10 and 20 turns, at 1e-9, 1e-6 and 1.37e-12, each
`Ok` in 0.9 s at most. What is left is the bar whose turns stand 40 ε apart,
and a thread turned or bored within a hair of its crest or its root. Neither
was asked again.
