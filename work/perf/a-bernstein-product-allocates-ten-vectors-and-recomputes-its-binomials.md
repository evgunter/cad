---
id: a-bernstein-product-allocates-ten-vectors-and-recomputes-its-binomials
kind: issue
title: A Bernstein product of two short rows allocates about ten vectors and recomputes its binomials, and the whole-edge contact reader made it a third to half of validate and revolve
status: closed
opened: 2026-12-22
priority: P1
cost: E
closed: 2026-12-22
---


## The finding

Between 2026-12-20 and 2026-12-21 the nightly's `validate` went from 911 to
1669 µs on one CPU model, `extrude` from 788 to 1281 µs and `two_bricks`
from 2621 to 3549 µs. Exact instruction counts per iteration
(callgrind, release, one thread) at `3cee88e` and `206ab86`:

| row | before | after | ratio |
|---|---|---|---|
| validate | 10,200,255 | 17,486,426 | 1.71 |
| extrude | 7,511,342 | 11,075,122 | 1.47 |
| union (two bricks) | 24,090,690 | 29,310,127 | 1.22 |
| revolve (washer) | 12,148,791 | 26,261,381 | 2.16 |

The profile difference puts 158M of the 159M added instructions of
`validate` in `geom_brep::contact::contact_over`, the whole-edge contact
reader (PR 9514). The reader is right to do the work it does; the cost is in
how its polynomials are formed:

- `geom_core::spline::derivative::row_product` copies both rows into
  one-column grids and calls the grid `product`, which allocates six
  binomial rows, an accumulator and an output on every call, for rows of two
  to nine coefficients. It is about two thirds of the reader's cost, most of
  that allocation.
- each binomial is folded in `u128` with a division per step
  (`spline::pieces::binomial`), every time.
- `Bern::zip` clones both operands through `Bern::elevated` where their
  degrees already agree.

The same product serves the curve × face table's composite and the
projected boxes' cells, so the saving reaches those too.

## What a fix is

One binomial table for every degree a product forms, exact by construction
and read as slices, and a product that allocates only its answer (or as near
as stays plain); a `zip` that borrows a side already at the degree. Same
association, same fold order, same bits at every scalar: no returned value
may move.

Measured with `tools/scn/count.sh` on the branch `analysis/speed/daily`,
which holds the numbers above and the profiles' reading.

## Closed

The product is stated once over borrowed coefficients and allocates an
accumulator and its answer alone; its binomials are rows of one table built at compile time,
which `compose` reads too; `Bern::zip` borrows a side already at the degree.
No bit of any product moves. Instructions per iteration at `f80a820d87`,
before and after:

| row | before | after | change |
|---|---|---|---|
| validate | 16,976,663 | 13,283,820 | -21.8% |
| extrude | 10,996,628 | 8,848,168 | -19.5% |
| union (two bricks) | 27,675,400 | 24,456,637 | -11.6% |
| revolve (washer) | 25,722,404 | 18,320,599 | -28.8% |

What was left of the rise was taken for the reader reading. Part of it was
not, measured on a cut: see below.

## The heap again, 2026-12-26

One more hole in a plate of 99 still spent 39% of its instructions in the
contact reader (`geom_brep::contact`), and a third of that was the heap and
the grids' general fold on rows of a few coefficients. Two changes take it
out: a form of degree seven or less is held in place
(`contact/coefficients.rs`), and `row_product` states its own fold, a
coefficient at a time (`row_product_terms`), so a product fills the row its
caller holds. No bit moves. Instructions in millions, one thread, release,
on main `0f02009a3cc` and with the change:

| operation | before | after | change |
|---|---|---|---|
| one more hole, 24 | 363.6 | 313.9 | -13.7% |
| one more hole, 99 | 1,386.7 | 1,196.8 | -13.7% |
| one more hole, 199 | 2,783.8 | 2,417.1 | -13.2% |
| one more dimple, 24 | 564.4 | 537.1 | -4.8% |
| the finish of an extrusion, 99 holes | 869.7 | 749.1 | -13.9% |
| one more hole, 9, at `Interval` | 1,208.5 | 1,195.9 | -1.0% |
| the finish, 9 holes, at `Interval` | 494.9 | 488.8 | -1.2% |

The reader is 358 million of the 1,197 that are left at 99 holes, and most of
it is arithmetic. That an edge's contact is read more than once for each cut
is `an-edge-asks-three-times-how-its-faces-meet-and-holds-no-answer`.
