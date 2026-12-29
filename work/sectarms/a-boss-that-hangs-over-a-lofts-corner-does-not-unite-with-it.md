---
id: a-boss-that-hangs-over-a-lofts-corner-does-not-unite-with-it
kind: issue
title: "A lofted boss that overhangs the rim of the loft under it does not unite with it: the guard is not told where their edges cross"
status: open
opened: 2026-12-26
priority: P0
refs: [a-union-of-two-lofts-refuses-where-their-corners-are-near-and-apart]
---


A union of a loft with a boss on its top face refuses
`CurvedPairUnsupported` where the boss's foot passes the loft's corner by more
than 3.2e-3, up to 0.1, the farthest tried. The same at ε 1e-9, 1e-6 and
1.37e-12, and in both orders. No pose gave a wrong body.

## Seen

Main `ae5e92e514`. The plinth is the square loft of half-widths 1, 1.3, 1 at
`z` 0, 0.5, 1. The boss's foot is `[0, 1] × [0.2, 1 + d]` at `z = 1`, and its
middle section, at 1.5, is `[0, 1.2]` by the foot's `y` range widened by a
tenth of it at each end: the poses *past* of
`work/sectarms/a-union-of-two-lofts-refuses-where-their-corners-are-near-and-apart.md`,
which holds the nearer ones.

One wall of the boss stands on the line of the plinth's side `x = 1`. It shares
that side from `y = 0.2` to the corner at `y = 1`, and overhangs from there.
So the two walls share part of a side, and the plinth's corner stands inside a
straight side of the boss. A boss whose foot ends short of the corner by 1.8e-3
or more unites.

Nearer in, `SplineCrossingUnsettled` came before the guard. An edge beside a
wall now reads clear, and so does a wall beside a wall, and the guard is what
refuses from 1e-6 up at ε 1e-9, in both orders. The pair it names there, as at
1e-2 and 5e-2, is a wall of each loft.

## Cause

Where the boss's foot edge crosses the plinth's rim, a wall of each loft touch
at one point, which lies inside a side of both. The guard is handed the sides
two walls share, their shared corners, and a corner of one on a side of the
other, but no point like this, and it refuses a touch on a side that it was not
told of. So it is not only the corner: a boss whose foot overhangs the rim
anywhere along it refuses.

## Cure

A point where an edge of one body crosses an edge of the other is handed in as
known, and read as a corner on a side is, over the four cells about it. What a
cell does not show stays a refusal. The gathering is in `crates/topo/src/boolean`
(`spline_known.rs`), the reading in `crates/geom-brep/src/ssi/pair.rs`.

## Done when

The poses unite for every `d` past the band, with the two volumes' sum, and so
does a boss that overhangs the rim away from a corner.
