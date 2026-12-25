---
id: a-cut-that-touches-a-bores-rim-refuses-its-names-as-a-kernel-bug
kind: issue
title: A split whose plane touches the rim of a bore and leans into it builds, and a document refuses it at name emission as a kernel bug
status: open
opened: 2026-12-25
priority: P1
cost: M
---


## Witness

A block x and y from -2 to 2, z from 0 to 1, less a cylinder of radius 0.5
about the z axis. Then a `Split` by the plane that holds the bottom rim's
tangent at azimuth 0.4 and leans off the wall's tangent plane by 0.3, to the
side on which it cuts the bore above the touch. Measured at `f64` and the
default ε, through Python, both halves asked:

| Bore | Lean 0.3 and 0.05, into the bore | The same leans, out into the block |
|---|---|---|
| extruded | refuses | builds |
| revolved, seam at 180 | refuses | builds |
| revolved, seam at 75 | refuses | builds |

The refusal calls it a kernel bug: "a split's crossing vertex holds neither one
piece of the edge it crosses nor both, and the other half does not hold both".
`topo` splits the solid, and only the names refuse. All of these refused
before the rim touch of a solid's own rim was named too, so nothing was lost.

## Why

A solid's own rim, touched, is one vertex of the half that holds it. A bore's
is not: the half that holds the rim is pinched to nothing at the touch, and
holds it as **two** vertices, one at each cusp. The rim, cut there and joined
back whole, runs from one to the other.

- `Joined::runs_along` in `crates/editor-core/src/names/emit_topo.rs` gives no
  run for an edge that is joined back whole and does not close, so both
  vertices hold no piece.
- Recording it is not enough. One vertex then says `Enters` and the other
  `Leaves`, and the other half's vertex at the touch holds no piece.
  `crossing_sense` says `Outside` only where **one** copy holds both pieces, and
  here two copies hold one each.

The unit row `a_split_touch_is_said_only_where_one_half_holds_both_pieces` pins
that second reading as intended, against a lost record passing for a touch, and
the doc of `crossing_sense` argues the same way. Both state as a rule what the
bore meets as a defect, so both change with the cure. The cure has
to tell two cusps from a crossing whose other piece's record was lost, and has
to give the two cusp vertices names that differ.

## Done

When the six poses of the middle column build in a document, both halves, with
one name per entity, and a lost record still
refuses.

See also `work/borders/a-cut-that-touches-a-rim-from-one-side-has-no-name-in-a-document.md`,
which is a solid's own rim.
