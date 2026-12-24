---
id: the-plane-pairs-offset-encloses-wider-than-mains-where-an-origin-stands-far-along-its-plane
kind: issue
title: The plane pair's offset encloses wider than the signed difference did where an origin stands far along its plane
status: closed
opened: 2026-11-29
closed: 2026-12-24
priority: P2
cost: M
---


## What

`plane_eq::PairReading::of` (`crates/geom-brep/src/plane_eq.rs:256`)
reads each plane's offset from the other at the point of that plane
nearest the extent's centre, `pᵢ = oᵢ + nᵢ × ((c − oᵢ) × nᵢ)`
(`plane_eq.rs:269`), and takes the larger magnitude
(`plane_eq.rs:278`). The placement term `nᵢ × ((c − oᵢ) × nᵢ)` carries
the stored origin's distance along its own plane, so at a boxed scalar
its enclosure widens with that distance, where the signed difference
`d₁ − σ·d₂` this form replaced did not read it.

## Measured

At `Interval`, in-ball poses (both planes meet the extent's ball), the
form at head `e0d35ce7692e` against main's two source files:

- 769 of 42,858 poses read `Undecided` where main reads `One`; 20 read
  the other way. The `f64` bounds of the same poses agree: the
  difference is the enclosure's width, not the value.
- With both origins in the region, the offset's enclosure is 0.72 of
  the band against main's 0.68.
- With an origin 30 or more extent radii along its plane, it is about
  1.0 of the band against main's 0.45: 2.2 times.

The delta review's poses (in-ball, origins to 1e3 radii; its
distribution, not this lane's): 425 of 8,850 boxed poses `Undecided`
where main reads `One`, 1 the other way.

The one driven instance found, by the delta review: the corpus
document `axis_projection`, whose plane pair's `Interval` margin is
`[0, 4.44e-15]` where main's is `[−2.22e-15, 2.22e-15]`, the same
verdict.

No corpus verdict moved on it: `editor-core`'s whole suite has the
base's reds and no other, and the `docm2` width ladder certifies from a
narrower width than on main.

## What a fix has to clear

The spelling that widens as main's does writes the point by a Lagrange
identity, `(c − oᵢ) − nᵢ·(nᵢ·(c − oᵢ))` scaled by `nᵢ·nᵢ`, and so is
zero as an expression only where `n·n` folds to one, which the
symbolic tier does not do for a normal spelled with a sign factor: that
is the proof loss this unit's second review measured (the 45-pair
matrix, 40 of 45 at 256 terms on the present form). A tighter
enclosure is measured against that matrix and against
`a_sign_factor_in_either_normal_or_both_costs_no_proof` before it is
built. The pair door's bound, `carrier_eq::plane_pair_bound`
(`crates/geom-brep/src/carrier_eq.rs:1024`), reads the same value.

## Parked on the read door (2026-12-06)

ERROR-DESIGN E12 (Ev, PR 7852): over a box a read encloses the
value's expression, and no site is re-spelled for the box's sake. This
row schedules a re-spelling, so it waits for the door and is re-judged
with it: whether the defect is still there with the door on, and
whether what remains is the door's or the site's
(`sites-re-spelled-for-a-boxs-sake-are-not-re-judged-once-a-read-encloses-the-expression`).

## Re-judged with the read door on (2026-12-23): gone over a box, still there where nothing moves

Over a box the door reads the offset of a plane moved along its normal
at its members' range at any distance of the origin. What this row
measured is plain `Interval` on fixed planes, where the door is shut.
`PairReading::of` has a new spelling since
(`n₁·(o₂ − o₁) + (n₁ × n₂)·((c − o₂) × n₂)`), measured again on
PR 9973 over 20,000 coplanar pairs a distance, its upper end against
the signed difference's:

| one origin along its plane | median | 90th percentile | largest offset read |
|---|---|---|---|
| 0.5 | 0.41 | 1.32 | 1.5e-15 |
| 30 | 2.06 | 2.81 | 3.1e-14 |
| 1e3 | 2.30 | 3.09 | 1.3e-12 |
| 1e6 | 2.30 | 3.11 | 1.7e-9 |

So a factor of two in rounding remains at the site. It decides a pose
only where the coordinates' own rounding is the band's size, and it
buys the identity proof under a sign factor. Not a box's re-spelling;
no verdict is known to move on it.

## Closed (2026-12-24, tracker clean-up): not wanted

The 2026-12-23 measurement found the defect gone over a box. What remains is a factor of about two in rounding on fixed planes, which buys the identity proof under a sign factor. It decides a pose only where the coordinates' own rounding is the size of the band, and no verdict is known to move on it.
