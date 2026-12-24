---
id: a-near-full-cone-wedges-gap-is-read-in-cells-narrower-than-itself-down-to-the-apex
kind: issue
title: A cone wedge turned a hundredth of a radian short of whole is read in thousands of cells, each narrower than its gap
status: open
opened: 2026-12-24
priority: P3
cost: M
---

## Finding

The triangle `(0,0) (1,0) (0,1)` revolved about `y` by `2π − x` is a cone
whose two flat caps stand `x` apart. Asked whether it is embedded
(`topo::clearance::embedded_at_rest`, default ε), it certifies, and the
number of cells grows as the gap closes: 1,796 splits at `x = 0.05`,
7,666 at 0.03, 23,696 at 0.01. Nearly all of them are in the two pairs of a
cap and the cone's side, about as many in each.

**Where the cells go** (traced at `x = 0.01`, on the embedding gate at
`be8ea023f5` with PR 10333's rule in). Every split is typed `Departure` at
the ruling the cap and the side share. The side's cell there reaches across
the gap, to beyond the side's other end, which is the other cap's ruling.
Cells that certify are `0.0088` rad wide; cells of `0.0177` split. The walk
halves by metres, so the cells it certifies are about as long as they are
wide, and the side is `0.01·r` wide at the gap at radius `r`: they shrink
with `r` all the way to the apex. 2,333 cells are certified in each pair.

**Why it is not obviously avoidable.** A cell wider than the gap holds both
rulings of the side, and lies on both sides of the cap's plane. Cells
narrower than the gap could be long, halved across and never along, which
would take tens of them and not thousands. Whether a long one certifies was
not tried.

The time at `x = 0.01` was mostly another cause, a search made at the wrong
count (PR 10333's lane, the PR that files this row): 19.3 s with it, 3.6 s
without, the splits the same.

## Done when

The wedge at `x = 0.01` takes a number of cells of the order of the one at
`0.05`, or this row says why each cell must be that small.
