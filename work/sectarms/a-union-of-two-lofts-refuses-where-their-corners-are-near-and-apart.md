---
id: a-union-of-two-lofts-refuses-where-their-corners-are-near-and-apart
kind: issue
title: A union of two lofts refuses where a corner of one is near a corner of the other and not at it
status: open
opened: 2026-12-24
priority: P0
---

Two lofts stacked with a corner of one's foot on a side of the other unite
(`crates/sweep/tests/walls_that_share_a_side.rs`,
`a_boss_on_part_of_a_side_unites`), unless that corner is near the other's own
corner. Then the union refuses typed, in both orders. No such pose gave a wrong
body.

## Seen

On main `ae5e92e514`, four distances a decade up to 0.1, from 0.3 ε at the two
coarser ε and from 1e-11 at 1.37e-12, both orders: 594 unions. Each that builds holds the two volumes' sum to 4e-15. The plinth is
the square loft of half-widths 1, 1.3, 1 at `z` 0, 0.5, 1. On it stands

- **slid**: a square loft of half-widths 1, 1.2, 1 at `z` 1, 1.5, 2, moved by
  `d` along `y`;
- **short** and **past**: a boss whose foot is `[0, 1] × [0.2, 1 ∓ d]`, and whose
  middle section is `[0, 1.2]` by the foot's `y` range widened by a tenth of it
  at each end, at the same `z`.

Where each stops refusing, by `d`:

| pose | ε | unites below | in the band | `SplineCrossingUnsettled` | then |
|---|---|---|---|---|---|
| slid | 1e-9 | 5.6e-10 | 1e-9 to 1e-8 | 1.8e-8 to 1.8e-4 | unites from 3.2e-4 |
| slid | 1e-6 | 5.6e-7 | 1e-6 to 1e-5 | 1.8e-5 to 5.6e-3 | unites from 1e-2 |
| slid | 1.37e-12 | not reached | 1e-11 to 1.8e-11 | 1.8e-11 to 5.6e-6 | unites from 1e-5 |
| short | 1e-9 | 3.2e-10 | 5.6e-10 to 1e-8 | 1.8e-8 to 1e-3 | unites from 1.8e-3 |
| short | 1e-6 | 5.6e-7 | 1e-6 to 1e-5 | 1.8e-5 to 1e-3 | unites from 1.8e-3 |
| short | 1.37e-12 | not reached | 1e-11 | 1.8e-11 to 1e-3 | unites from 1.8e-3 |
| past, plinth first | 1e-9 | 3.2e-10 | 5.6e-10 to 1e-8 | 1.8e-8 to 3.2e-3 | `CurvedPairUnsupported` to 0.1 |
| past, plinth first | 1e-6 | 3.2e-7 | 5.6e-7 to 1e-5 | 1.8e-5 to 3.2e-3 | `CurvedPairUnsupported` to 0.1 |
| past, plinth first | 1.37e-12 | not reached | 1e-11 to 3.2e-11 | 5.6e-11 to 3.2e-3 | `CurvedPairUnsupported` to 0.1 |

"In the band" takes in the refusals `CurvedPairUnsupported`, `Escalated`,
`CurvedPierceEscalated` and `CrossingInsertion`, and one unsettled crossing at 1 ε.
Slid and short read alike in either order, but at the band's edge. Past, boss
first, the pair refuses `CurvedPairUnsupported` from 1.8e-4 at the two finer ε,
and `GermSectionUnbuilt` from 1e-5 to 1e-4 at 1.37e-12.

`SplineCrossingUnsettled` is the reading of an edge against a spline face
(`crates/topo/src/boolean/reduce.rs`, `spline_interior`), and comes before the
interior-loop guard. It says `Floor` or `Spent` in all but five of its refusals,
which say `Refused` (1.37e-12). To ten ε the corners are in the band, and a
refusal is right. Past it they are plainly apart, and where the refusals end
is a length that follows ε weakly or not at all.

## What an edge beside a wall now reads

The walk refused because it read a box of the edge and the wall axis by axis:
beside a leaning wall no box longer than the gap was clear, so it ran out of
boxes (`Spent`) or stopped at its floor (`Floor`). It now reads the box along
the one direction the two stand apart in
(`crates/geom-brep/src/curve_face/spline_face/apart.rs`), and no edge of these
poses is unsettled past the band, as drawn or turned 2 rad about
`(0.3, −0.5, 0.81)`, at the three ε. The longest walk is 703 boxes of 4,097.

The search for where two walls cross, which comes next, reads a wall in a
frame of its own, and no longer runs out beside the other wall. As drawn, both
orders, 4 to 13 s a union in a debug build:

| pose | `d` at ε 1e-9 | at 1e-6 | at 1.37e-12 | answer |
|---|---|---|---|---|
| slid | 1e-7, 1e-6, 1e-5, 1e-4, 1e-3 | 1e-4, 1e-3 | 1e-6, 1e-3 | unites |
| short | 1e-6, 1e-5, 1e-4, 1e-3 | 1e-4, 1e-3 | 1e-6, 1e-3 | unites |
| past | 1e-6, 1e-5, 1e-4, 1e-3 | 1e-4, 1e-3 | 1e-6, 1e-3 | `CurvedPairUnsupported`, the interior-loop guard |

Each union holds the two volumes' sum to 2e-15.

**Turned by 2 rad**, at ε 1e-9 and `d` 1e-5 and 1e-3, *short* unites, and
*slid* and *past* stop at a wall against a plane:
`work/sectarms/a-loft-wall-turned-off-the-axes-spends-its-search-against-a-near-lofts-plane.md`.

## Done when

*Slid*, *short* and *past* unite from 1e-3 down to 1e-6 at ε 1e-9, as drawn and
turned, but for what the guard refuses of *past*, which has its own row:
`work/sectarms/a-boss-that-hangs-over-a-lofts-corner-does-not-unite-with-it.md`.
