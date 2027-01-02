---
id: a-wall-of-wide-weights-reads-a-box-of-rounding-wider-than-its-members-since-whole-wall-volume
kind: issue
title: A wall of wide weights reads a box of rounding wider than its members at the least ε since PR 11816
status: closed
opened: 2026-12-30
priority: P2
cost: M
closed: 2027-01-02
---


The three rows of `crates/sweep/tests/a_wall_over_wide_weights_is_read.rs` that
measure a body over a box of weights (`a_volume_under_…`, `a_void_beside_…`,
`a_block_apart_from_…`) turned red at the least ε at **LATHE PR 11816** ("An uncut
lofted wall's volume is read once, along its strips", merge `9157d0a93b6`).
Bisected over main's first-parent merges between the 12-28 and 12-29 nightlies,
in a release build. Main `6355d31ecc2` (2026-12-29) fails the same way.

```
the volume over [(0.4, 0.4), (0.4, 0.4)]: Interval(DInterval { lo: 4.550029310816805, hi: 4.5500293206985996, dec: Def }) is a claim beside Interval(DInterval { lo: 4.550029315757478, hi: 4.5500293157575085, dec: Def })
```

Over the box of rounding alone the wide body's bracket is about 9.9e-9 wide. The
row allows twice its member's width and 1e3 ε beside it, about 1.4e-9. The member
is still inside the bracket, so this is a looser answer, not a wrong one. The
same PR tightened the lofted cylinder's census rows and the ball on a round
loft's axis at 1e-6, whose pins come off in the same GREEN PR.

GREEN (lane C, round 16) pinned the three rows at the least ε.

## Done when

The wide body's bracket over a box of rounding is within the row's bar again at
the least ε, or the row says why reading along the strips pads it so, and the
pins come off.

## Closed: the members moved, and the wide body's bracket narrowed too

The width of the volume's bracket over the box of rounding at `(0.4, 0.4)`, in
m³, at `9157d0a93b6`'s first parent and on main `fa9f9d3302`:

| ε | | before | now |
|---|---|---|---|
| 1e-9 | the wide body | 5.6e-6 | 9.9e-9 |
| | its member | 5.6e-6 | 3.0e-14 |
| 1.37e-12 | the wide body | 2.5e-8 | 9.9e-9 |
| | its member | 2.2e-8 | 3.0e-14 |

Nothing pads the wide body. A weight that is a bracket is not shown to stand
still along `v`, even beside an equal one
(`PatchNet::weights_constant_along_v`), so its wall is read as one whose weights
move, before PR 11816 and since. The member's weights do stand still, and its
wall is read along the strips. The row's bar was twice the member's width, which
fell by six to eight orders.

The strips are no reading for the box. Where `w` may move along `v`, `∫ N/w³ dv`
is not `∫ N dv` over one `w³`, and what parts them is a charge of the weights'
width that no row asks for.

The bar is now twice the wider of the box's own member and the member at
`(0.4, 0.3)`, whose weights do move and whose wall is read as the box's is
(1.02e-8). The three rows hold it at the three ε, and their pins are off.
