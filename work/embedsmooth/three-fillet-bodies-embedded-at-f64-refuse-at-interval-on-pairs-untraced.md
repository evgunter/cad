---
id: three-fillet-bodies-embedded-at-f64-refuse-at-interval-on-pairs-untraced
kind: issue
title: Fillet bodies whose support planes now hold at their tangent joints refuse at Interval, and one at f64, on other pairs: a wall plane against a corner patch at a vertex alone, a strip against a patch across their meridian, two walls across a tangent seam, and one depth budget, none traced
status: open
opened: 2026-11-22
priority: P0
cost: M
refs: [a-line-tangent-to-an-arc-at-their-vertex-is-read-by-no-corner-presentation]
---

## Finding

From lane `embed/tangent-corner` (2026-11-22). With a support plane's
tangent joints read
(`a-line-tangent-to-an-arc-at-their-vertex-is-read-by-no-corner-presentation`),
the fillet bodies of that row get past the plane against the corner
patch across its arc, and some then refuse on a pair that reading does
not touch. None of these is traced to its exit.

**Three bodies pinned in `crates/sweep/tests/self_intersection_proves_injectivity.rs`**
(`a_support_face_c1_through_a_vertex_at_interval`), each `Embedded` at
`f64` in three poses and refused at `Interval` as built, through
`topo::clearance::embedded` at the default depth and 65,536 pairs:

| body | at `Interval` |
|---|---|
| the inset corner, three edges filleted at 0.1 | `Uncertified { Departure }`, a wall plane against the torus patch at a vertex they share alone |
| a 2 × 1.2 × 0.5 plate of corner radius 0.3, every edge filleted at 0.1 | `Uncertified { Departure }`, a cylinder strip against a torus patch across an edge (their meridian) |
| the four-arc barrel, every edge filleted at 0.05 | `Uncertified { Departure }`, cylinder against cylinder across an edge (two walls at their tangent seam) |

In each, every support plane against every patch it shares an arc
with holds at `Interval`, asked alone.

That table is main `0c1eb97ad`. With main `02a9a2df4` merged in, the
inset corner at `Interval` reads `Budget(Depth { max_cell_depth: 40 })`
instead, at the default ε and at 1e−6; the other two read as above.
Which pair the door names first moves with the build, so the suite row
pins only that the three are refused, and prints what each reads. At
ε = 1e−12 the three do not fillet at `Interval` at all (the band's own
escalation), and the row says so and skips them.

The inset corner's pair, read with the gate's cell trace on
`band_mixed_corner_reach::the_inset_witness_fillets_or_escalates_at_every_eps_row`
(its `Interval` body): plane `8v3` against torus `15v3` at vertex
`23v1`, depth 40. The torus is presented with the vertex as its corner
point in every cell; the plane is presented, the vertex its corner
point too, in cells down to `0.0625` wide, and is `Local` in every
smaller one traced, the last
`u ∈ (0.39956, 0.4000000000000038)`, `v ∈ (0.22500, 0.22559)`. Which
of `present_plane`'s clauses returns is not read.

**The same shapes in the census tests of the row, gate asking**
(`Interval` asks reached once the `f64` ask before them holds):
- cylinder against torus across an edge:
  `band_closed_mixed_chain_shapes::arcs_flanking_a_short_flat_fillet_whole`
  (`3v1 × 19v1`, `49v1`),
  `band_mixed_rim_shared_supports::a_rounded_plate_with_a_round_hole_fillets_every_edge_in_one_call`
  and `holes_beside_a_corner_build_in_one_call_as_in_sequence`
  (`3v3 × 21v1`, `55v1`),
  `rectangular_holes_ending_at_a_corners_window_build_at_pappus`
  (`3v3 × 23v1`, `61v1`);
- cylinder against cylinder: `a_four_arc_barrel_fillets_whole`
  (`3v1 × 4v1`, edge `14v1`), and at a vertex alone
  `a_cross_drilled_plates_top_rim_fillets_with_the_bore_on_its_mates`
  (`3v1 × 28v1`, `28v1`);
- at `f64`, `band_mixed_corner_reach::the_bracket_builds_at_the_witness_sizes_and_up_to_its_real_limit`
  refuses `Budget(Depth { max_cell_depth: 40 })`, where before the
  change it refused plane against torus across the arc `39v1`.

`the-filleted-drum-at-interval-refuses-on-a-straddling-rate-at-its-tangent-seam`
may be the barrel's cause; that is not checked.

## What is needed

Each traced to its cell and exit, then re-homed on the row that owns
its cause or given one.


## 2026-12-02: the rounded plate's whole refusal is the tangent-seam row's (EMBEDSMOOTH lane drum-remeasure)

On main `985009a7b7` the whole rounded plate at `Interval` stops at
`Budget(Pairs)`, wall plane `6v1` against fillet cylinder `22v1`
across their ruling, the cylinder presented in the cell past the
ruling as a `2.6e-14` rad rectangle: the exit traced on
`the-filleted-drum-at-interval-refuses-on-a-straddling-rate-at-its-tangent-seam`
(its 2026-12-02 section), where the three-arc disc's two walls across
their seam take the same exit. The four-arc barrel was not
re-measured.

## 2026-12-02: re-measured with a zero side's heading read off the chart's derivative (EMBEDSMOOTH lane sliver-heading)

Branch `embedsmooth/sliver-heading` against main `985009a7b7`, default
ε, the verdict door asked directly of each body the blend built
(temporary hook, removed), `discharged / splits`. What the branch
changes is on
`the-filleted-drum-at-interval-refuses-on-a-straddling-rate-at-its-tangent-seam`
(its `## Built`).

**Closed by it** (main → here, at `Interval`; every `f64` twin Embedded
on both):

- the rounded plate, whole: `Budget(Pairs)` `6v1 × 22v1` → Embedded,
  2,472 / 2,356 (pinned so);
- the inset corner, whole: Embedded on main already, 909 / 861;
- `arcs_flanking_a_short_flat_fillet_whole`, `2 × 1.2, R 0.45`:
  `Budget(Pairs)` `6v1 × 22v1`, 47,279 / 65,368 → Embedded, 2,922 / 2,754;
  `2 × 1, R 0.45`: `Uncertified` `1v1 × 30v1` across `60v1`, 33,453 /
  46,589 → Embedded, 2,853 / 2,685;
- `a_rounded_plate_with_a_round_hole_fillets_every_edge_in_one_call`:
  `Budget(Pairs)` `1v1 × 33v1`, 48,472 / 65,409 → Embedded, 6,292 / 6,165;
- `rectangular_holes_ending_at_a_corners_window_build_at_pappus`, its
  seven `Interval` bodies: `Budget(Pairs)` (`2v1 × 26v1` six times,
  `1v1 × 34v1` once, about 47,400 / 65,400 each) → all Embedded,
  4,729 / 4,593 to 4,966 / 4,818;
- `a_cross_drilled_plates_top_rim_fillets_with_the_bore_on_its_mates`:
  `Budget(Pairs)` `6v1 × 24v1`, 45,542 / 65,453 → Embedded, 3,018 / 2,935;
- `holes_beside_a_corner_build_in_one_call_as_in_sequence`, three of its
  four `Interval` bodies: `Budget(Pairs)` (`1v1 × 37v1` twice,
  `1v1 × 33v1`) → Embedded, 5,442 / 5,309, 5,446 / 5,309,
  7,114 / 6,971.

**Still refusing, traced to the exit** (temporary print at
`departure`'s split, removed):

- **The rounded octagon** (`arcs_flanking_a_short_flat_fillet_whole`,
  `Interval` only; `f64` Embedded, 6,334 / 6,092). Main: `Uncertified`
  `1v1 × 52v1` across `114v1`, 13,316 / 13,454; here: `Uncertified`
  wall cylinder `3v1` against band `18v1` across `49v1`, 11,778 /
  11,792. In all 206 unparted visits of that pair the cylinder's cell
  is `u ∈ (6.28318530717954005, 6.28318530717958712)`, 4.7e-14 rad, the
  cell past its ruling at the end of its whole-turn window
  (`clearance::window_of`), presented with no zero (`Zero::None`):
  the shared cell there is the arc `49v1` and the vertex it ends at on
  that ruling, not the ruling. The band is presented by `Side(YLo)` on
  `49v1` or a corner point. The arc's own plane reads the band
  `Negative` and the cylinder's sliver by value, which straddles at the
  vertex; the graph separator decides neither or only the band. The
  tangent-seam row's mechanism (a cell past a ruling holding only its
  enclosure) presented another way; no heading reaches a `Zero::None`
  reading, and a window narrowed to the face's pcurve span would remove
  the cell.
- **The four-arc barrel**, `r = 0.05`: refuses at `f64` too, on main
  and here (main 4,961 / 4,962 at `f64`, 6,695 / 6,880 at `Interval`),
  `Uncertified` top plane `1v1` against band `15v1` across `29v1`,
  where this row's table had cylinder against cylinder. Both scalars:
  in each of the 20 unparted visits the plane is presented by a
  `Curve(XHi)` and the band by `Side(YHi)` on `29v1` over its whole
  quarter tube, `v ∈ (0, π/2)`, never split across it; the circle's own
  plane decides neither face, the graph separator only the plane.
  Not a sliver; not this mechanism.
- **`holes_beside_a_corner_build_in_one_call_as_in_sequence`'s fourth
  body**: main `Budget(Pairs)` `10v1 × 37v1` at `Interval`; here
  `Uncertified` top plane `1v1` against fillet cylinder `33v1` across
  `69v1` (9,646 / 9,679), the pair its `f64` twin refuses on, on main
  and here (8,344 / 8,289); one more `f64` body of the test refuses
  `1v1 × 32v1` across `66v1` on both (untraced). In each unparted visit of `1v1 × 33v1` the
  cylinder's rectangle is its whole quarter turn,
  `u ∈ (3π/4, 5π/4)`, never split in `u`, its side on `69v1`; the
  plane through the line and the graph both read the plane `Positive`
  and the cylinder nothing. Not a sliver; not this mechanism.

`band_mixed_corner_reach::the_bracket_builds_at_the_witness_sizes_and_up_to_its_real_limit`
at `f64` was not re-measured.

## The barrel's exit, traced (EMBEDCORNER, lane `embedcorner/curve-corner`, 2026-12-02)

With a plane face's corner of two curves read as one run
(`a-corner-of-two-curves-is-read-as-no-run`, PR 8028), the four-arc
barrel is `Embedded` at `f64` in every pose and each cap holds against
each patch it shares an arc with at `Interval`. The whole body still
refuses at `Interval` as built: before the change the door named the
cap against a patch at their corner (plane `1v1` × torus `15v1`, the
plane `Structural` at the vertex), and now names the side walls. The
census door (`TMP_GATE`, branch `embedcorner/curve-corner-measure`) on
`band_closed_mixed_chain_shapes::a_four_arc_barrel_fillets_whole`:
cylinder `3v1` against cylinder `4v1` across the line edge `14v1` (two
side walls at their tangent seam), depth 40, `departure`'s
`split:unparted` return: both presented, `3v1` by its side
(`u ∈ (1.17196, 1.17503)`, `v ∈ (0.05, 0.05156)`), `4v1` with no zero
on a rectangle `2.8e-14` wide in `u` at `u = 2π` (`u ∈ (6.28242,
6.283185307179587)`), no separator parting them. In the suite row
`self_intersection_proves_injectivity::a_four_arc_barrel_holds_at_f64_and_refuses_at_its_walls_seam_at_interval_in_every_pose`,
at `Interval`, the barrel refuses so as built, turned and a hundred
units off, and the barrel drawn off the dyadic grid refuses
`Budget(Depth)` on the same two walls in those poses; both are
`Embedded` mirrored.
