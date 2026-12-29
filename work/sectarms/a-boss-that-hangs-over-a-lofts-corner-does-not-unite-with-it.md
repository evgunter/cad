---
id: a-boss-that-hangs-over-a-lofts-corner-does-not-unite-with-it
kind: issue
title: A lofted boss that hangs millimetres or more past a corner of the loft under it does not unite with it
status: open
opened: 2026-12-26
priority: P1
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

## Not traced

The refusal is the interior-loop guard's, on a pair of spline walls. Which
pair, and what of the shared side reaches the guard, was not read.

## Done when

The poses unite for every `d` past the band, with the two volumes' sum.
