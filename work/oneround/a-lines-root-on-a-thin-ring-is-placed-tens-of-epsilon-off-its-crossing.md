---
id: a-lines-root-on-a-thin-ring-is-placed-tens-of-epsilon-off-its-crossing
kind: issue
title: A line's root on a thin ring is placed tens of epsilon off its crossing, so a point beside the ring reads on the wrong side
status: closed
opened: 2026-12-27
priority: P0
cost: H
branch: oneround/torus-root-place
refs: [11880, line-torus-coefficients-lose-a-shallow-crossing-to-their-formation, solid-contains-torus-roots-and-reach-incidence-divide-by-what-may-vanish]
closed: 2027-01-02
pr: 12435
---


## Finding

Found by both reviews of PR 11880 (2026-12-27), on main too, point for point.
`line_torus_roots` (`crates/geom-brep/src/curve_face/line_quadric.rs`) places a
line's roots by a quartic about the line's closest approach, and two things put
a root off its crossing:

1. **`q̂` is set to zero.** Where `q̂` over the squared lever is in the band's zero,
   `depressed_quartic_roots` (`quartic.rs`, its second rung) solves the quartic
   without it, and its doc says that the root error is "bounded by the band
   itself". It is about `ε·R/(8r)` over the sine. Measured against the crossing
   found by bisection, `R` = 1.5 m, at `f64`, the same at 1e-9 and at the least ε:

   | R/r | root off by | the `Interval` enclosure |
   |---|---|---|
   | 3 | 0.6 ε | misses the crossing |
   | 30 | 5.6 ε | misses it |
   | 100 | 18.7 ε | misses it |
   | 300 | 56 ε | misses it |

2. **The coefficients round.** They are differences of terms in `R²` and `R⁴`,
   which moves a root by about `u·R²/r`, by estimate, whatever the sine.

**What comes of it** (`point_in_solid`, at R/r about 300 with the ray within an ε
or so of square to the axis):

- **a plain ring** and a point 12 ε to 60 ε off its outer side: 95 of 600 read
  wrong at the least ε and 69 of 600 at 1e-9, on main and with PR 11880 alike. At
  R/r about 100, 1 of 300 at each; at about 30, none of 1,200; at 1e-6 none;
- **a ring-shaped cavity beside a flat-sided one** 12 ε to 60 ε clear of it, and a
  point deep in the first: 62 of 400 on main at the least ε. PR 11880 reads all
  400 right, since the flat side's own root is good;
- **a ring-shaped cavity beside its own twin**, as far clear: both crossings are
  misplaced, so PR 11880 can show a false order. The wrong points are not close to
  a surface: one is 0.4 mm deep in the cavity.

  | ε | R/r about | points | main wrong | with PR 11880 |
  |---|---|---|---|---|
  | least | 100 | 400 | 19 | 0 |
  | least | 300 | 400 | 142 | 49 |
  | least | 1,000 | 400 | 172 | 145 |
  | 1e-9 | 100 | 400 | 19 | 0 |
  | 1e-9 | 300 | 400 | 110 | 31 |
  | 1e-9 | 1,000 | 400 | 36 | 26 |

  No point that main reads right is wrong with PR 11880. One of them, from the
  second review's probe (`ring 1 400 300 0 0 1` at the least ε; the probe and its
  table are described in `review/solid-contain-order/report-2.md` at
  `ef64f622d5`): R 1.7583, r 4.701e-3, the twin 12.6 ε clear, the point 3.0e8 ε
  inside, read `In`.

No Boolean was found that a ring gets wrong; the reviewer's check of them was too
weak to say either way.

## What would close it

The count and the place are two questions. The count is the quartic's own sign
algebra, which is exact on its coefficients. The place is a root of the line's
distance to the torus, read at the point: `hypot(ρ − R, z) − r`, a length that
cancels nothing of the ring's size. So a root is placed on that distance, near
the quartic's, with `q̂` never dropped; and at an enclosure what is returned is
shown to hold the crossing.

**It has to pass** the twin rings above, all read right; and the torus joins
`every_root_but_a_toruss_is_placed_on_its_own_carrier`
(`topo::solid_contain::along::rows`), which holds every other door's root to half
an ε of its own carrier. With the torus let in as the row draws it now, `R/r` from
1.1 to 4, it is red at the least ε alone; so it joins with thin rings drawn too,
`R/r` to 1,000.

`line-torus-coefficients-lose-a-shallow-crossing-to-their-formation` is the
same formation, for the count alone.

## Closed (2027-01-02)

The quartic answers the count, and where to look. Each place is read on the
line's own distance to the torus, `hypot(ρ − R, z) − r`, between the halves of
what parts the quartic's roots (`crates/geom-brep/src/curve_face/torus_place.rs`):
the distance has the tube's two sides at a window's ends, so each window holds
one crossing, and at an enclosure the answer is shown to hold it. Where the ends
do not read so, the line is refused (`Unsettled::Unparted`).

Measured over 141,000 rays at R/r 3 to 1e5, `R` 1.5 m and 300 m, at the three ε:
a root's point is off the tube by 2e-14 m at most at 1.5 m and 5e-12 m at 300 m,
and no enclosure misses its crossing.

| at the least ε unless said | the quartic's root | now |
|---|---|---|
| a point 12 to 60 ε off a ring at R/r 300, read wrong | 5 of 600 (1e-9: 5) | 0 (0) |
| a point in a ring cavity beside its twin, R/r 300 | 16 of 400 (1e-9: 16) | 0 (0) |
| hollow rings at R/r 1e4 to 1e5 that revolve | 933 of 1,500 | 1,500 |
| and of those, rings with a point read wrong | 15 | 0 |

The twins' first column is on PR 11880's head, the others on main.

**What a root is good to.** Its point is on the line and the tube to a rounding.
Its place along the line is good to that over the sine, so on a shallow ray at
300 m it is off its crossing by up to 18 ε at the least ε: that is the pose's own
condition.

`line-torus-coefficients-lose-a-shallow-crossing-to-their-formation` is not
closed by this: the count is the quartic's still. At `R` = 300 m and R/r past
1e3, a line 1 to 30 `Kε` deep in the tube is counted a miss in about a tenth of
the draws at the least ε, and in none at 1e-9.
