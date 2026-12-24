---
id: a-rest-that-starts-beside-a-spline-faces-side-does-not-clear
kind: issue
title: At the least ε a rest that starts just past a spline face's side stops at the cutter's floor, a twentieth of the band short of clear
status: open
opened: 2026-12-23
priority: P3
cost: E
---

**What is left (2026-12-24).** With PR 10153 the rests below clear at ε
`1e-6`, `1e-9`, `1e-11` and `2e-12`. At the least ε, `1.37e-12`, eight of the ten that
`clearance::part_distance::path_rows::a_rest_that_starts_beside_a_spline_faces_side_clears`
reads do not: `Undecided(Floor)`, the low end at 0.94 to 0.95 of the band as
read at `1e-12`.
Such a rest starts a tenth of a band past the band, at about 1.09 of it, and
the bracket at the cutter's floor is about 0.15 of a band wide there. The
two that rise at 0.3 from 20 ε inside the side clear. None is read in the
band. The row pins this.

**Why P3**: a valid body with an edge off a spline face's side is refused, on
a budget, at the least ε alone.

**Done when** the ten clear at the least ε. What follows is the finding as it
was made at `1e-9`, and how it closed there.

Found by the last fix pass of PR 10124, on straight edges off a side of the
twisted wall (`z = 0.6·x·y`, its face `[0.1, 0.9]²`), at ε `1e-9`, dev build.

An edge that runs off a spline face's side ends its head just past the side, at
10.94 ε from it, and its rest starts there. The rest is read by
`read_to_face` (`crates/topo/src/clearance/part_distance.rs`), and does not
clear, though the edge only goes further off:

| edge, from the side at (0.5, 0.9) or (0.9, 0.3) | the rest reads | time |
|---|---|---|
| square off it, in the wall's tangent plane | `AtBand((0, 1.09e-8))` | 283 s |
| the same, from 20 ε inside the side | `AtBand((0, 1.09e-8))` | 263 s |
| square off it, rising at 1e-3 | `AtBand((1.09e-11, 3.5e-8))` | 808 s |
| rising at 0.3, from 20 ε inside the side | `Undecided(Cuts, (8.5e-9, 3.2e-8))` | 30 s |

**It is not where the head ends.** The last one, started at 11.008 ε, where the
search by halving ended its head, spends its cuts as well, and clears in 2.8 s
from 20 ε and in 0.9 s from 1009 ε.

**What it costs once the rest ask is wired**: a valid body with an edge off a
spline face's side refuses, on a budget. Nothing asks for a rest today.

**Not traced.** The likely cause is that no foot beside the side is placed: a
spline's trim carries no certified error, so its stops are cleared at the band
(`an-edge-leaving-a-spindle-or-spline-face-over-its-interior-has-no-surface-stratum`),
and the rest is then left to cells cut beside its start.


## They clear with the trim's certified error (2026-12-24)

Read at ε `1e-9`, opt level 1, from both sides' points, with a rise at 0.3
from the side itself as well:

| tree | the four edges, and the fifth |
|---|---|
| `embed/a-station-only-where-it-pays` on `ae26562538` (the rest ask with PRs 10102, 10124 and 10176) | none clears: `AtBand`, in 0.07 to 27 s |
| the same with PR 10153 (`embed/spline-trim-error` at `c8b6391408`) | all clear, in 0.01 to 0.31 s |

So the cause is as presumed: with no certified error for the side, a cell
within a band past it stays undecided. PR 10153 mends it at this ε, and the row
named at the top holds the four.
