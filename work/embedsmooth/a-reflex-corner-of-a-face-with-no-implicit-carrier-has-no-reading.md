---
id: a-reflex-corner-of-a-face-with-no-implicit-carrier-has-no-reading
kind: issue
title: A cell at a reflex corner of a torus, spindle or spline face is read by no separator, since only the face's own carrier reads a reflex corner and implicit_of builds none for those kinds
status: open
opened: 2026-11-22
priority: P2
cost: H
---


## Finding

Filed by EMBED's lane `embed/iso-end` (2026-11-22), where it was the
option weighed and not built.

At a reflex corner `V` of a face `F`, the face's part of a cell holding
`V` is the cell less a quadrant, or the whole cell with `V` on a side.
No first-order separator that holds the shared edge's carrier signs it:

- `planes_through`, `graph_of` and the partner's carrier vanish on the
  shared edge's chart line past `V`, which is `F`'s interior, and `F`'s
  part lies on both sides of that line;
- at a vertex alone, a separator through `V` that is transverse to `F`
  cuts `F` along a curve through `V`, one of whose tangent rays enters
  `F`'s 270°.

The corner is read only by `F`'s own carrier, in the departure arm's
carrier separator (`departure`, `implicit_of`), which reads the
partner's presentation and never `F`'s. `implicit_of`
(`crates/topo/src/injective.rs`) builds a carrier for a plane, a
cylinder, a sphere and a cone only. **A torus, a spindle, a NURBS face
(and an `Approx` one) at a reflex corner has no reading at any depth**:
the pair splits to `Budget(Depth)` and refuses `Uncertified { Departure }`.

The argument's one premise is that a separator holds the shared edge's
carrier and departs at first order. A second-order separator (one
whose zero set on `F` ends at `V`, departing quadratically) or one that
holds no carrier would escape it. The engine builds neither.

## Population

None of the 83 tests of `a-cell-past-an-iso-edges-end-is-clipped-by-its-whole-line`
is one (their reflex faces are cylinders and planes). Not searched for on the census's torus and spline buckets: the
torus buckets traced so far exit at `vacuous`
(`vacuous-reads-a-cell-at-a-corner-local-at-every-depth`), not here.
P2 until a body is found that reaches it.

## What a reading would take

Cut the cell once at `V`'s coordinate line rather than bisect it, a
split rule in `clearance` (`split_by`). Each child pair is then
certified alone. The child beside the shared edge has a side that is
edge for part of its length and the face's interior past the edge's
end, read against a partner whose zero set is the shared cell, by the
face's injectivity by kind, as `Zero::Past` is read
(`partial_zero`, `past_read`). The other child meets the shared cell at
`V` alone, and the vertex plane (`planes_through`'s vertex arm) reads
it. Each child still needs its partner presented.

## Witnesses, and a ring torus's carrier (2026-12-12, `embedsmooth/reflex-carrier`)

**Witnesses, by kind.**

- **Torus at a reflex corner: none refuses for want of a carrier.** The
  live torus reflex corners are `sweep::all
  a_reflex_corner_on_a_cells_side` (the coaxial seam, the bar on the
  donut's meridian plane, the vertex on the box face, the notched half
  donut). On main they embed at `f64` but for two mirrored poses, through
  `corner_cut` and the side and past readings, and they refuse at
  `Interval`. Every one of those refusals is filed under a cause of its
  own: a line enclosed wider than the touch
  (`a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner`),
  a line a rounding inside the cell
  (`a-cell-opposite-a-reflex-corner-whose-line-lies-a-rounding-inside-it-names-no-corner`),
  the mirrored bar
  (`the-bar-on-the-donuts-meridian-plane-mirrored-refuses-at-f64`). With
  a torus carrier built (below), all of them still refuse as pinned:
  none was waiting on the carrier.
- **Spindle: unreachable.** A Boolean on a spindle face is refused at
  its operand gate (`CurvedPairUnsupported`, measured: the apple
  `(0.4, 1)` and the lemon `(−0.5, 1)` less a box, three placements
  each), and a revolve alone mints no reflex corner. No body reaches a
  spindle face at a corner, so it is given no carrier.
- **Spline: none found, and a fork.** The census's spline refusals
  (`measure/gate/census-c2a0c41f40.json` on `embed/gate-measure`) are a
  loft's seam and spline rows' tangent edges, none at a reflex corner. A
  spline has no global implicit, so a reading there is a different
  separator (a local one, second order or a local implicit fit with its
  own error bound): a design fork, not built.

**What the carrier does reach.** Hosted probe of `sweep` and `topo` with
the slow set, against the same probe on main (runs `48565917193`,
`48596672433`): the one row that moves is
`a_torus_wall_corner_against_its_cutting_plane::the_fat_rings_wide_bar_differences_are_pinned_in_every_pose`.
The bar less the fat ring (`(1, 0.6)`, bar half-width `0.3`) refused
`Departure` on a plane against the torus in every pose at both scalars
(`a-square-run-is-signed-as-built-but-refuses-turned-moved-or-mirrored`,
its untraced residue); with the carrier it is embedded in all ten. Traced
(`RC_TRACE`, scratch only): every new certificate is the torus face's own
carrier read against a side plane met at one vertex alone, where the
bar's two sides cross inside the tube. That corner is convex on the
torus face and is not a chart corner (its edges are spirics), so it is
not this row's shape. The other 32 reds of the probe are red on main
too.

**The carrier** (`implicit_of`, `Implicit::Torus` in
`crates/topo/src/injective.rs`): a ring torus's distance from its core
circle less its tube radius, `√((ρ − R)² + h²) − r`, not the quartic.
Its argument is at its site. The carrier arm needs only that the face
lies on the zero set and that the other face is enclosed off it, so the
sign is never what certifies; for a ring torus (`R > r`, decided at
mint) the zero set is the torus alone, so the quartic's and a spindle's
extra sheet does not arise. It is a distance less a constant, unit
gradient and 1-Lipschitz, not smooth on the axis or the core circle,
where the rate divides by an enclosure holding zero and reads no sign.
Its second derivative is not read (`second` answers `None`), so the
second-order arm reads no torus.

**Pins.** `the_fat_rings_wide_bar_differences_are_pinned_in_every_pose`
now holds both differences embedded; the rate rows (`injective::rate_rows`)
take the torus into their derivative rows and add
`a_torus_carrier_reads_no_sign_where_it_is_not_smooth`. Mutants, run
locally only: four, each red on its own row: the torus arm removed from `implicit_of` and `R` read 1% long each turn `the_fat_rings_wide_bar_differences_are_pinned_in_every_pose` red; the rate's radial term without its `ρ − R` factor turns the two derivative rows red; the value as the squared form `(ρ − R)² + h² − r²` turns the derivative, gradient-norm and no-sign rows red.

**Left open on this row**: a reflex corner of a spindle or spline face
has no reading still, the spindle unreachable and the spline a fork with
no witness. A torus's reflex corner now has its carrier's reading where
the partner is presented and lies off the tube.

**Where the carrier lands (2026-12-13, orchestrator).** EMBED's open
PR 8652 (`embed/torus-carrier`, row
`work/embed/a-plane-face-in-a-torus-meridians-plane-has-no-separator-but-the-torus-carrier.md`)
builds the same carrier with its second derivative and a spindle arm,
and moves the same row; review A of 9049 found the duplicate. 9049's
code is dropped and its PR closed; the measurements above stand as
evidence for 8652. Review A's findings on 9049's carrier (the no-sign
half of its rate row pins nothing; `second_order_edge` now splits a
torus edge to the floor where it refused at once) are passed to EMBED
for 8652. What this row keeps is the spline reflex corner, with no
witness, so it drops to P3.

## A body that reaches it, 2026-12-24

`topo::test_support::barrel_solid_with_a_pocket`: a spline wall with the mouth
of a flat-sided pocket in it, valid by tier 3. At the mouth's corners the wall
fills three quarters of the turn. The wall face by itself is `Embedded`.
Against the pocket's sides it is refused `Uncertified { arm: Departure }` at an
edge of the mouth, `f64`, ε 1e-9, wherever the mouth stands (measured in the
lane that read closed walls in their cover). The refusal was not traced to its
cell, so that it is this row's corner is a reading of the shape, not a trace.

## A body reaches the spline case (2026-12-26, `embedcorner/spline-corner`)

The witness the row lacked. `sweep::all
a_square_cornered_loft_is_read_at_its_corners`'s bite: the degree-2 loft of
a square of half-width `½z` flared to `0.6875z` and drawn in again (`z` =
20 mm), less the box `x > 0.2z, y > 0.1z, z > 0.4z`. On main `c10d6c7bd07`
and with that lane's fold-back past a curved edge, at `f64`, ε 1e-9, it
refuses `Uncertified { Departure }` across an edge of a loft wall in all
five poses (as built: the box's side `y = 0.1z` against the loft wall, across
their shared edge, at the wall's corner where that side leaves it).

Traced (scratch only): the refusing cells hold that vertex, a reflex corner
of the wall's chart where two spline edges meet square to its axes. Both
faces are presented in the deep cells once the corner is read (the fold-back
reads the wall's convex corners; the reflex one is the wall less a quadrant).
The wall's part straddles the plane `y = 0.1z`, so the plane's carrier does
not sign it, and no plane through the shared edge parts the two: this row's
mechanism, on a spline face. What the row's "What a reading would take"
names (cut the cell at `V`'s coordinate line) would part the two children.

Asked pair by pair (main `54f9dc5454` merged, 2026-12-27), four pairs refuse
so alone, each across the edge where a face of the box leaves a loft wall:
the sides `x = 0.2z` and `y = 0.1z` and the floor `z = 0.4z`, against the
`+y` wall, the `+x` wall and both. Which the whole question reports first is
the sweep's order and moves between mains (`y = 0.1z` on `c10d6c7bd07` and
again since this merge, `x = 0.2z` between).

The priority stays with EMBEDSMOOTH. The row's own text set P2 once a body
reaches it; this one reaches it through `subtract` alone, with no draft or
door beyond the at-rest gate.

## A spline witness (EMBEDGATE, 2026-12-28)

**A slot cut through a bent loft wall.** The bar of
`crates/sweep/tests/a_lofts_wall_that_comes_back_on_itself.rs`, less the block
`[-0.1, 0.1] × [-0.1, 0.1] × [0.7, 0.95]`. The slot goes through the wall inside the
bend, so at each corner of its mouth the wall fills three quarters of a turn.

Main `4cd384029a8`, `f64`, ε 1e-9, that wall (`6v1`) against a flat wall of the slot:

| legs apart | pair | answer |
|---|---|---|
| 0.2 m | 6v1/11v3, 6v1/10v5 | `Uncertified`, `Departure` at their shared edge, the depth floor; 669 splits, 22 to 27 s |
| 1e-3 m | 6v1/11v3 | the same; 616 splits, 22 s |

- **How near the legs are has nothing to do with it.**
- The walk goes to the depth floor at the mouth's corners alone, such as
  `(-0.0212, ±0.1, 0.7)`. The plane has a convex corner there and the spline wall a
  reflex one, which is this row's shape.
- **No separator is tried there.** The spline wall's part of such a cell is presented
  at no depth (`Unpresented::Local`), and it has no carrier of its own to sign the
  plane by. The plane's corner is presented in most of those cells, and the plane has a
  carrier, but there is nothing presented of the wall to read it on. Logged in 11v3's
  walk at 0.2 m on PR 10475's head `5c4a54b59af`.
- **PR 10475 does not free it** (same head: the same 669 splits and refusal). It reads
  a plane face's corner in a turned chart, and here the plane's corner is read already.
- Main finishes the body and the gate would refuse it. So would any window cut
  through a curved loft wall, if this is the cause: a single flatter body was not
  tried.

The row's P3 rested on there being no witness.

## 2026-12-28: splines have witnesses

EMBEDGATE traced the pairs of a plane and a spline wall that refuse `Departure`
at an edge (main with PR 12059 merged in, ε 1e-9, on
`sweep`'s spline Boolean tests). All but one refuse at a **reflex corner of the
spline wall**, where the tool cuts a notch or a hole in it.

- **Bodies:** `spline_subtract_intersect_census`'s loft prism by a brick across
  its wall and by a slab through every wall; the lofted cylinder by a brick, a
  rod and a slab; `band_subdivided_side_walls`, `degree1_loft_slabs` and
  `a_partner_across_a_lofted_wall_is_joined_on_its_section_value`.
- **What fails:** the wall's part is presented at no depth (`Local`), or is read
  as one run past the corner, which the other face cannot sign. The other face
  is presented. Most pairs split to depth 40 at those corners. One in each of the
  slab's bodies refuses at once, both faces being stuck at the vertex.
- **Priority P2:** a hole in a lofted wall is an ordinary body. Main's builds do
  not ask the embedding question, so nothing refuses there today, but the landing
  gate asks it of every result.

**Planned:** EMBEDGATE builds the reading after its fix to the fold-back past a
curved edge and PR 12059, unless this program already has one. The cell is cut
at the vertex's two chart lines, and each quarter is presented by readers that
exist. Its orchestrator ruled on 2026-12-28 that this is a local change and no
fork.
