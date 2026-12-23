---
id: a-bernstein-product-allocates-ten-vectors-and-recomputes-its-binomials
kind: issue
title: A Bernstein product of two short rows allocates about ten vectors and recomputes its binomials, and the whole-edge contact reader made it a third to half of validate and revolve
status: open
opened: 2026-12-22
priority: P1
cost: E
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
