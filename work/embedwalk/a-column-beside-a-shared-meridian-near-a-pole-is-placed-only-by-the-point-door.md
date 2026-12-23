---
id: a-column-beside-a-shared-meridian-near-a-pole-is-placed-only-by-the-point-door
kind: issue
title: A column of the one-chart reading within the band of a shared meridian near a pole is placed only by the point door in space, which declines it: place it by the chart (ray parity over the lifted rows)
status: open
opened: 2026-12-15
priority: P1
---


## Finding

Split out of
`two-lunes-of-one-balls-sphere-sharing-meridians-and-a-pole-spend-the-pair-budget`
(its section of 2026-12-14, `embedwalk/lune-meridian`).

The one-chart reading of two faces of one sphere
(`injective::one_sphere_meets_on_shared`, asked by `clearance::one_sphere`)
places each column between the shared meridians off one face by its
station, through the face's point door in space
(`cell_region::station_region`, through what is now `clearance::Candidate::station_door`). The
door decides at the band. A column within the band of a shared meridian
has its station within the band of the meridian too, so neither face's
door places it, and the reading declines.

On the two lunes' witnesses this is what still refuses after the
reading: hosted `probe.yml` run 49478543773 traced the pair at the depth
floor. `1v3`'s cell `u ∈ [−5e−324, 1.198e−5]`, from the window's south
end to `v = −1.5707903`, holds the pole. `2v1`'s cell is
`u ∈ [1.198e−5, 1.798e−5]`, `v ∈ [−1.5707933, −1.5707903]`. The cells
meet along one side beside the shared meridian `u = 0`, `4.5e−6` rad
from the pole. The column's station lies about `5e−11` R from the
meridian. Every cell that near both the pole and the meridian lies
within the band of the meridian, so no smaller cell helps. The departure
does not part the pair either.

## Owed

Place a column off a face by the chart, not by the door in space: ray
parity of the column's station over the face's lifted rows' chart boxes,
as `pcurves_rings` places a ring. Such a reading decides a column that
lies within the band of a shared meridian in space but is apart from it
in the chart. It rests on premise P (the face is the image of the chart
region its rows bound; `sphere_pole_slivers`' docs), as the rest of the
reading does.

## 2026-12-16 (`embedwalk/lune-column`): the chart places a column; the witnesses never reach it

**The chart places the column.** `injective::SphereChain`
(`sphere_chain`, `places_off`) lifts each face's rows as a chain of
chart boxes. A station is placed off the face only where four things
hold:

- the station is in the band;
- the westmost crossing on its latitude certifies that the loop runs
  with the face's sense;
- on every whole-turn copy of the chain, each box meets the next, and
  the signed crossings of the ray east from the station sum to zero;
- every box that holds both the station's latitude and its longitude is
  halved off the ray, or the reading declines.

It rests on more than premise P: `places_off`'s docs list what is checked
(no ring, a lift that closes, the loop's sense) and what is assumed (the
face on its sense's side of its loop, a simple lifted loop). It places no
station at a latitude the loop does not cross, and none within about
`1e-9` of a curved row.

`clearance::one_sphere` composes this placement with the point door:

- door `Out`: the station is off;
- door `In`: the station is on, and the chart is not consulted;
- door on an edge, on a vertex, or undecided: the chart decides.

The chart therefore accepts nothing the door refuses, and decides no new
verdict kind. A column whose middle rounds onto its open end is read at
its closed end. One of the witnesses' columns, at `u = −5e−324`, is such
a column.

**The witnesses never reach the reading.** (The `two_lunes` revolved
ball does: its carrier is a point enclosure, and its root pair is
certified there unsplit.) Their sphere's lifted axis
is no point enclosure, so `one_sphere_value` reads it as two spheres. On
main, at 9355's merge, and on the gate, `1v3`/`2v1` refuse
`Budget(Pairs)` as before PR 9355.

Filed as
`the-one-chart-reading-is-never-asked-of-the-lune-witnesses-whose-sphere-axis-is-no-point`:
a design fork, open. With the carriers read as one sphere (a
MEASUREMENT-ONLY relaxation), `union` and `unit − off` embed at the
gate's budgets at all four ε, with 2,124 and 482 splits (runs 49918944042,
49921150322, 49921167302, 49921192977). Main alone, relaxed the same
way, refuses `Uncertified{Departure}` (run 49912727311).

Open until that row settles and the witnesses embed unrelaxed.
