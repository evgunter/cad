---
id: the-self-crossing-check-reads-a-screw-wall-turn-by-turn
kind: issue
title: The self-crossing check searches a screw's walls turn by turn, though its flat section already answers
status: closed
opened: 2026-12-24
closed: 2026-12-28
priority: P1
cost: M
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

The census of the same bodies is NEWVERBS's
`the-census-of-a-screws-body-searches-its-walls-and-gives-up`.

## Built (2026-12-28)

`topo::screw_faces` answers it, for a pair of faces whole and before any cell
is cut, and `CellReceipt::by_section` counts what it answered. Three things came
out other than this row describes:

- **`sections_meet` does not answer two walls that share a strut.** It says that
  the curves meet at their joint alone. The stored walls are each a little off
  their screw, and could still cross beside the strut. The stored nets answer
  there: they hold the strut as one column of poles, and part from it on
  opposite sides (`geom::surfaces::screw_fit`'s `apart`).
- **Every climb that the curves' heights allow is asked, and not one.** Two
  finished faces do not show that their section is connected, which the
  argument from one climb needs. How many there are is the section's own.
- **The strays are read off the stored net**, and not off what the wall was
  certified at.

What it leaves: `the-asks-beside-a-shared-edge-grow-with-a-threads-turns` (the
walk is no longer what a thread costs, and those asks are),
`a-boxed-threads-walls-are-searched-turn-by-turn`, and a cut wall against the
cutter's cylinder. The guard by `general_routes_of` is not what the tests hold: a
split count of none is, on the receipt.
