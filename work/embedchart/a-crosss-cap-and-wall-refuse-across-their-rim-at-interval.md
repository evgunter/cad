---
id: a-crosss-cap-and-wall-refuse-across-their-rim-at-interval
kind: issue
title: The equal rods' cross (∪, meeting axes) holds at f64 but refuses at Interval off the grid mirrored, at a rod's cap against its own wall across the rim
status: closed
closed: 2026-12-05
pr: 8328
opened: 2026-12-02
priority: P2
cost: M
---

## Finding

Found by `embedchart/node-corner` (its body row
`self_intersection_proves_injectivity::a_nodes_corners_hold`,
which pins it). Two equal rods with meeting axes (`node_operations`:
radius `r`, half-length `4r`, `A` about `z`, `B` about `z` turned
`θ` about `x`, each profile's arcs meeting at azimuth `0.4`) united
hold at `f64` in every pose, on the dyadic grid (`r = 1`, `θ = π/2`) and
off it (`r = 0.7`, `θ = 1.1`). At `Interval` every pose refuses, and
not at a node: on the grid `Refused(Budget { Depth 40 })` between `A`'s
cap (`z = 4`, face `1v1`) and `A`'s own wall face reaching that rim
(`5v3`), the distance walk's cells at the same rim point (cap chart
`(−0.92, −0.39)`, wall `u ∈ [π, π + 0.003]`, `v ≈ 8`); off the grid a
hundred units out `Uncertified { Departure }` across the cap's rim
edge (`6v1`); mirrored across a generic plane, `Refused(Budget { Depth
40 })` between the two walls (`3v1`, `A`'s, at `u ≈ π + 0.14`,
`v ≈ 3.75`; `10v5`, `B`'s, at `u ≈ π + 0.15`, `v ≈ 4.25`), a distance walk
near the node `N₋` but not at it. Each operand alone holds at `Interval` in the same
poses, so the union's rebuilt cap and wall faces, not the rods, are
what refuses.

The walk stopped at the node before `embedchart/node-corner` read its
corners, so this was masked, not introduced: the node's corner refused
at depth 0 first.

Not traced further: whether the pair is walked by distance because its
shared rim edge is not found near the cell (`Near::of`), or because the
`Interval` wall's window or presentation at the rim drops it. Probe
(`MEASUREMENT ONLY`, `embedchart/node-corner-measure`):
`self_intersection_proves_injectivity::tmp_node_classes` prints every
pose's verdict at both scalars, `tmp_node_operands` each operand alone
and the union's faces; run with `TMP_GATE=1` for each refusal's site.

## Re-measured 2026-12-03 (`embedchart/nodes-union-repin`)

**The mirrored witness was not between the walls near `N₋`, and PR 8075
cleared it.** `3v1 × 10v5` meet only at the vertex where `A`'s seam line
meets `B`'s on the section ellipse `y = z`, `(−0.921, −0.389, −0.389)`
before the mirror. The walk ran to depth 40 in cells past that corner,
on the carriers' crossing, with `10v5`'s cell off its face. Since PR
8075 `cell_region` places such cells `Outside`: the ellipse arc beside
them is read clear piece by piece. Read on past the first refusal,
every on-grid pose refused at the four symmetric pairs of that shape
(`3v1 × 10v5`, `4v3 × 11v3`, `5v3 × 16v1`, `8v3 × 9v3`), and none of
them refuses now. The on-grid mirror refused there and nowhere else,
so it holds and its row pins it holding. The soundness trace and the
oracles are in
`work/green/main-red-the-nodes-union-at-interval-holds-mirrored-against-its-pin-since-past-corner.md`.

**What is left.** Seven `Interval` legs still refuse. Each leg's full
list of refusals, read on, is the same before PR 8075 and after it,
less those four pairs. First exits on main:

| leg | first exit |
|---|---|
| on the grid, as built | `Uncertified { Departure }`, `4v3 × 10v5` across `B`'s seam line `10v3` |
| on the grid, turned | `Uncertified { Departure }`, cap `2v1 × 3v1` across the rim `1v1` |
| on the grid, a hundred units off | `Budget { Depth 40 }`, `4v3 × 7v5` (`B`'s wall and cap) |
| off the grid, as built | `Budget { Depth 40 }`, `4v3 × 11v5` |
| off the grid, turned / mirrored | `Uncertified { Departure }`, cap `1v1 × 5v5` across the rim `6v1` |
| off the grid, a hundred units off | `Budget { Depth 40 }`, `1v1 × 5v5` |

Read on, the on-grid legs also refuse at the caps' rims against their
walls (`7v5 × 10v5` across `16v5`, `9v3 × 12v7` across `26v3`,
`12v7 × 16v1` across `14v7`) and across the seam lines (`9v3 × 16v1`
across `13v7` and `17v7`, `4v3 × 10v5` across `22v3`). All are
`Departure` or depth-floor refusals. Lists:
`embedchart/nodes-union-repin-measure`, `measure/nodes-union/readon-*.txt`.

## The difference too (embedchart/lens-pencil, 2026-12-04)

Once the lens's pencil reads `∖`'s nodes, `∖`'s two solids, each asked
alone, hold at `f64` in all eight poses (on and off the grid); at
`Interval` a solid holds or refuses `Uncertified { Departure }` across a
cap's rim (on the grid edge `6v1`, cap `1v1` against wall `8v3`; turned or
off the grid also edges `1v1`, `2v1` of the other solid's cap `2v1`). The
row `self_intersection_proves_injectivity::a_nodes_lens_is_parted_by_its_pencil`
(renamed from `a_nodes_lens_refuses_at_second_order`) pins it.

## Re-measured 2026-12-05 (`embedchart/extent-sliver`)

**Six of the seven legs hold.** With a face's extent read at its
corners (`clearance::extent_of` meets the joint into a monotone row
with the held line's end, unit
`a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero`),
`∪` at `Interval` holds on the grid in all four poses and off the grid
as built, turned and a hundred units off (sweep `all`, dev profile at
opt-level 1). Each of those legs' first exits above was a wall's cell
past its seam line or rim keeping a sliver of the wall's extent.

One leg is left, and `a_nodes_corners_hold` pins it
(`UNION_REFUSES_AT_INTERVAL`):

| leg | first exit |
|---|---|
| off the grid, mirrored across a generic plane | `Uncertified { Departure }`, cap `1v1 × 5v5` across the rim `6v1` |

Not read on past that first exit, and not traced.

## 2026-12-05: the last `∪` leg holds (EMBEDSMOOTH, `embedsmooth/lift-corners`)

With the certificate's door reading each use's chart ends as the
joint's one enclosure (`clearance::boundary_of` through
`Lift::joint_reading`: the joint's point, the meet where a row meets a
column, hulled with both images' own values there, as
`crates/topo/README.md`'s lift row states for an enclosure reader),
`a_nodes_corners_hold`'s last pinned leg, off the grid mirrored across
a generic plane, holds at `Interval`. The pin
(`UNION_REFUSES_AT_INTERVAL`) is gone and `∪` is asked at both scalars
like `∩`. Not traced to the cell; the leg's exit was the cap across the
rim `6v1`, a joint of the rim with the wall's seam.

Left for this row: `∖` at `Interval`, which
`a_nodes_lens_is_parted_by_its_pencil` still allows to refuse across a
cap's rim, not re-measured here.

## Closed (EMBEDCHART, 2026-12-05)

The last leg (off the grid, `∪`, mirrored across a generic plane) holds
since `embedchart/clip-end-k`, confirmed by its own run, not assumed.
It refused at the wall `5v5`'s cell `u ∈ (6.2801, τ)`, `v ∈ (5.5986,
5.6)`, whose face part is the sliver at the corner where the rim `12v1`
meets the seam ruling `13v1`: the rim's `u` end there was its map's
`[−1.07e-14, 1.07e-14]` (a turn on), short of the ruling's held
`[−2.97e-14, 2.95e-14]`. Read as the corner, it holds; with the end read
by its map again it refuses at the same pair. `a_nodes_corners_hold`
asserts every leg holding at both scalars.
