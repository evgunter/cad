---
id: the-band-on-the-sides-of-a-change-of-side-is-unguarded
kind: issue
title: the band on each side of a change of side is pinned by no row: a station read on one sign but not past the band, on either side alone, leaves every row green
status: open
opened: 2026-12-15
priority: P2
cost: E
refs: [a-crossing-between-free-form-faces-that-meet-has-no-side-to-read]
---


## Finding (embed/wedge-clears fix pass 3, 2026-12-15)

`injective::passes`' `side` reads a station as a side only where its
signed distance to the crossed carrier is decided past the band
(`decide(SELF_INTERSECTION_DEPARTURE, …)`, `Positive` or `Negative`).
Two mutants loosen one side:

- **b**: a station whose enclosure is strictly negative but not past
  the band is read as the negative side (`_ if s.hi() < 0.0`);
- **b2**: the same on the positive side (`_ if s.lo() > 0.0`).

Both reviewers of PR 8359 (delta round 2) built them, and the "either
side loose, at least one past the band" form too. Every row stays green
at both scalars, the control tongue included. Mutant c (both sides
loose) is red only on
`topo tongue_rows::…::a_dip_no_deeper_than_the_band_is_never_told_it_crosses`.

## What was tried (45 min)

- The dipped tongue half a band deep (`d = band/(2t)`, t 1e-3 and
  1e-4), as built: b and b2 green (reviewers).
- The same body with `A`'s and `B`'s planes re-charted so their chart
  axis runs at 45° to the dip's floor edge, so that a loose station
  can stand strictly inside `B`'s trim rather than on a cell edge the
  trim lies on. Then the same with `A`'s carrier normal reversed and its
  sense flipped, so the loose side is positive. On the head all four
  settings read `Budget { Pairs }` at both scalars; under b they read
  the same, not `Crosses`.

The loose side of a crossing no deeper than the band is a strip about
`band/t` wide against one face's trim edge, and the walk's pairs there
are not split into a cell that holds a loose station strictly inside
its trim, a deep station past the band, and a meeting set placed inside
the other face, before the pair budget ends the walk. The reviewers'
wedges stored ±0.8ε off their edge are certified in one or two splits,
before any side is read.

## The question

A body that a crossing with one side past the band and the other inside
it reads not-`Crosses` on the head and `Crosses` under b and b2: a
smaller fixture where that strip is a cell's width at a shallow depth
of the walk, or a direct row on `passes` with hand-built pieces.
