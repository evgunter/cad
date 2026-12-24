---
id: the-self-crossing-check-reads-a-screw-wall-turn-by-turn
kind: issue
title: The self-crossing check searches a screw's walls turn by turn, though its flat section already answers
status: open
opened: 2026-12-24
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
  second moved along the axis by `k` climbs, for each `k` that the two
  curves' heights allow, both ways. Where the section's plane is square to
  the axis only `k = 0` is asked. `joined` and `beside` are read from the
  edges and vertices that the two faces share.
- A flat end needs no search: its plane is square to the axis at an end of
  the rise, so a wall meets it only in its own rim.

The walls are fits within a quarter of ε of what they describe, so a gap
between two sections that is decided past the band leaves the walls apart.

Trimmed faces, once a boolean cuts a screw's wall, are parts of the same
walls, so "they do not meet" still holds. "They meet" would have to be read
again within the trims.

## Done when

The check answers a 20-turn rod and a 20-turn spring from the section, in a
time that does not grow with the turns, and a test fails if it takes the
general route (`geom::surfaces::screw::general_routes_of`).
