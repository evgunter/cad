---
id: the-bar-on-the-donuts-meridian-plane-mirrored-refuses-at-f64
kind: issue
title: The bar on the donut's meridian plane, mirrored across a generic plane, refuses its union and difference at f64 on main and with the reflex corner presented
status: closed
closed: 2026-12-17
opened: 2026-12-05
priority: P2
cost: M
---


## Finding

From `embedchart/reflex-present` (2026-12-05). The bar on the donut's
meridian plane (the ring torus `(2, 0.5)` about `y`, the bar
`[−3, 3] × [0.2, 1.2] × [0, 3]`), mirrored across the plane through
`(0.1, −0.2, 0.4)` normal to `(1, 2, 3)`, its image's rows completed,
refuses the door at `f64`:

- `T ∪ P`: `Uncertified`, `Departure`, two torus faces across their
  shared edge (`4v1` and `5v3` across `4v1`);
- `T − P`: `Uncertified`, `Departure`, a plane face against a torus.

Main refuses both the same way (it refuses the bar in every pose, the
reflex corner unread). With the reflex corner presented
(`embedchart/reflex-present`), the other four poses of both ops embed,
so these two are the mirror's. The torus pair's split cells stay wide
(`u` widths `0.196` in the departure trace, `TMP_TR` on
`embedchart/reflex-present-measure`): not traced to its exit.

**Reproducer:** `sweep::all a_reflex_corner_on_a_cells_side::the_bar_on_the_meridian_plane_is_embedded_at_f64`
pins both as refusing.

## Masked since PR 8275's one-sided touch (2026-12-05)

With the touch made one-sided, the bar's `T ∪ P` and `T − P` refuse in
every pose at `f64`, all on a plane and a torus
(`a-chart-line-a-rounding-of-the-grid-inside-a-cell-at-a-reflex-corner-is-never-its-side`),
so the mirrored pose's own refusal is no longer told apart. It is
measured above on the two-sided touch: mirrored, `T ∪ P` on two tori,
`T − P` on a plane and a torus. Re-read once that row lands.

## Re-read after `embedchart/grid-on-line` (2026-12-05)

Unmasked: the other four poses of `T ∪ P` and `T − P` embed at `f64`,
and the mirrored pose refuses as first measured above: `T ∪ P` on two
tori (`4v1`, `5v3` across `4v1`), `T − P` on a plane and a torus (`2v9`,
`4v1` across `15v1`). `the_bar_on_the_meridian_plane_at_f64` pins both
(`mirrored_bar`). At `Interval` the same torus pair is now where `T ∪ P`
refuses in the four unmirrored poses (the plane's pair cut at its
corner): cells `u (9.228428419920014, 9.424777960769378)`, `4v1` at
`v (−π/2, 3.2e-15)` with zero `Side(YLo)` and `5v3` at
`v (3.926990816987296, 4.712388980384812)` with `Side(YHi)`; the
meridian's plane `None`/`None`, the graph `None`/`Negative`.

## 2026-12-10 — under the per-cell depth floor (EMBEDCONE, PR 8930)

Evidence only. With the walk's depth floor read per cell on area
(`topo::clearance::below_floor`), the mirrored bar's `T ∪ P` at `f64`
no longer refuses on its two tori. It refuses `Uncertified { Departure }`
on a plane and a torus across edge `15v1`, as its `T − P` does (hosted
probe 48693466918). Every op at `Interval` now refuses on a plane and a torus
too. Before, `T ∪ P` refused on two tori in the four unmirrored poses;
the coaxial seam's `A ∪ B` and `B − A` did as well, swept `π/4`,
`0.7` and `0.9`. Every pose pinned embedded still reads `Embedded`. PR
8930 re-pins `crates/sweep/tests/a_reflex_corner_on_a_cells_side.rs`.

## Moved by lane `embedsmooth/iso-mint` (2026-12-10, PR 8898)

`corner_cut` (`crates/topo/src/injective.rs`) cuts a cell at a reflex
chart corner whose other line lies on the cell's side (up to
`few_ulps`), across that side at the corner's cut line, where that cut
line's enclosure is within the touch of the cut (`line_on_side` on the
face-side half); a wider one halves the cell as before. With it the
mirrored `T ∪ P` and `T − P` read `Embedded` at `f64`, and
`the_bar_on_the_meridian_plane_at_f64` pins every op embedded in all
five poses. Yours to close.

## 2026-12-17 — closed (lane `embedchart/torus-seam`)

Closed on PR 8898's evidence above. On main `ea522803a2`,
`sweep::all a_reflex_corner_on_a_cells_side::the_bar_on_the_meridian_plane_at_f64`
pins every op `Embedded` in all five poses, the mirrored `T ∪ P` and
`T − P` included. The seamed fat torus's pair across its equator
(`two-torus-faces-across-a-seam-in-the-seamed-fat-torus-are-both-unpresented-at-the-seam`)
is not this row's cause. There the faces' extent is lost to
`clearance::extent_of`'s whole-turn guard, and here the cell at a
reflex corner was cut.
