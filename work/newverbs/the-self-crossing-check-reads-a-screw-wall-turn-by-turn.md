---
id: the-self-crossing-check-reads-a-screw-wall-turn-by-turn
kind: issue
title: The self-crossing check searches a screw's walls turn by turn, though its flat section already answers
status: parked
opened: 2026-12-24
priority: P1
cost: M
blocked_on: [12202]
---

EMBEDGATE is adding a check that a finished body's boundary does not cross
itself (`work/embedgate/the-at-rest-gate-certifies-embedding.md`). Asked of
a screw's walls as spline faces it searches every pair of cells of every
turn: 39 to 46 s on six turns (this program's log, 2026-12-24). It is not in
the finish on main yet, so nothing pays this today except a shell.

**The answer is known from the section.** Two walls of one screw meet only
where the curve of one meets the curve of the other moved along the axis by
a whole number of climbs, and a wall meets itself only where its own curve
does. `sweep::screw_sweep` asks that before it builds anything. What the
check has to call:

- `Surface::screw()` on both faces gives each wall's screw and curve
  (`geom::SweptByScrew`). The two are one screw's where
  `SweptByScrew::same_motion` says so.
- `topo::screw_turns::sections_meet` answers for one pair of curves, the
  second moved along the axis by one climb, either way, and as they stand
  where the pair is not one curve. One climb answers for every climb of a
  section that is connected (that module's docs prove it); two walls that
  are not joined by others are asked for each climb that their heights
  allow. Where the section's plane is square to the axis nothing is moved.
  `joined` is read from the vertices that the two faces share.
- A flat end needs no search: its plane is square to the axis at an end of
  the rise, so a wall meets it only in its own rim.

**A gap between the sections is not the gap between the walls.** Walls lean
through the section's plane, and stand nearer than their curves do by up to
`√(1 + (climb/2πr)²)`: 160 times on a climb of 1 m at 1 mm. So a gap past
the band in the section can be a crossing's distance on the body. The band to
ask with is `topo::screw_turns::Stance::nearness`, given the walls' climb,
their stance to the axis and what the two stray by.

Trimmed faces, once a boolean cuts a screw's wall, are parts of the same
walls, so "they do not meet" still holds. "They meet" would have to be read
again within the trims.

## Done when

The check answers a 20-turn rod and a 20-turn spring from the section, in a
time that does not grow with the turns, and a test fails if it takes the
general route (`geom::surfaces::screw::general_routes_of`). That guard sees
only the readers that call it, in a test build, and its list is the whole
process's: whatever search the check makes has to be made to call it, and
the test shown to fail with the search left in.

**`validate_pseudomanifold` gives up on the same bodies.** Its search of a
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

## 2027-01-02: it is built, in EMBEDGATE's PR 12202

That draft answers a thread's walls from the section, at any number of turns,
and moves this row to `work/embedgate`. Nothing is to be built here beside it.

**`validate_pseudomanifold` answers these bodies now**, on main at
`e5ff1672a73`: a rod and a spring of 1, 2, 10 and 20 turns, at 1e-9, 1e-6 and
1.37e-12, each `Ok` in 0.9 s at most. So what is said above of a rod of 10
turns and a spring of 20 no longer holds. Not asked again: the bar whose turns
stand 40 ε apart, and threads turned or bored within a hair of the crest or the
root.
