---
id: a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges
kind: issue
title: "Where four sheets meet on a line or a curve, the join does not re-pair them as the material decides, and the result refuses CoincidentWedges Overlap"
status: closed
opened: 2026-10-25
priority: P1
cost: H
closed: 2027-01-02
branch: cleavetail/four-sheets-pair-by-material
refs: [revert-re-pairs-the-sheets-on-a-line-where-coincident-edges-meet]
---


Found by the claims review of PR 5544
(`cleave/boolean-closes-a-slits-face`, row
`a-boolean-closes-a-slits-face-across-its-line`).

## What

An operand `y` carries a slit or zero-area ring in face F, and the
other solid `x` has an edge along the slit's line that ends inside it.
`x − y` builds coincident edges on the line, from the slit's tip to
where `x`'s edge ends, whose material wedges overlap, and the result
gate refuses `CoincidentWedges { fault: Overlap }` (`boolean/ops.rs`, `gate`).
Where `x`'s edge runs the slit's whole length, or past it, the same
difference builds sound.

Witnesses, from the review's probe (the plate less the lying void of
`a_ring_crossed_along_its_line_places_its_germs_apart.rs`; the slab
less the keel vee of `a_keel_on_the_floor_subtracts_as_a_slit.rs`), at
rest and turned:

- ring-groove, short: a box straddling the top less a pyramid lying in
  it, its reflex edge along the ring to 0.3 of the ring's 0.5, `x − y`;
- keel ring and wall to wall, both slit origins (the Boolean's and the
  split's), the box under and around less the wide vee, the vee
  `(2.2, 3.4)` (`half`) and, wall to wall, `(1.7, 2.3)` (`part`), `x − y`.

Before PR 5544 the ring-groove and keel-ring cells refused
`SlitLineCrossed` `Closes` in `recl`; they now reach the gate. The
wall-to-wall cells were read on PR 5544's head only.

## Fix

The re-pairing of the sheets on a line where coincident edges meet, the
material deciding the edges (`crates/topo/README.md`, tier 3), in the
join: here, where `x`'s edge ends inside the slit, the slit's two edges
part at that end into the stretch `x` crosses and the stretch it does
not. Then pin these cells building.

## Note (2026-10-26, branch `cleave/flush-partners-at-a-slit-build`)

The box `[−1, 5]² × [−1, 0.5]` less the wide vee along `(1.7, 2.3)` or
`(2.2, 3.4)` of the keel, less the slab with the trench closed at both
ends or open at one, `x − y`, joins these cells there: the closing now
parts the keel across the vee's stretch (`slit::part_mid_slit`), where
it refused `SlitFaceClosesMidSlit` on main, and the stretches beyond
refuse `CoincidentWedges` `Overlap`, at ε default, 1e-6 and 1e-12, at rest,
turned and flipped and turned. Pinned (Boolean's and split's slit, the
closed keel, `(1.7, 2.3)`) by
`a_keel_on_the_floor_subtracts_as_a_slit::a_face_closed_across_part_of_the_slit_refuses_typed`.

- 2026-11-03 — moved from CLEAVE to CLEAVETAIL by `git mv` when CLEAVE closed, id and body unchanged (CLEAVE had no dispatchable row above P2 left, and CLEAVETAIL is its own tail on the same ground; Ev, in chat).

## Merged from a-box-straddling-the-ringed-top-less-the-plate-refuses-line-wedges

Found by the flush-partners-at-a-slit lane (`cleave/flush-partners-at-a-slit-build`),
the same on main `be2b7a139c`, at ε default, 1e-6 and 1e-12, at rest,
turned, and flipped and turned.

### What

`y` is the plate `PLATE` less the pyramid lying under its top
(`apex_pyramid(below(lying(0)))`), its top carrying the pyramid's ray
as a zero-area ring from `MEET` to `MEET + bearing(60, 0.5, 0)`. `x` is
the box `[1, 2] × [0.5, 1.5] × [0.3, 1.5]` straddling the top over the
whole ring. `x − y` is the box's part above the top and the void, which
touch along the ring's line: the void's wedge below the line and a
face of the upper part continuing across it. It refuses
`CoincidentWedges { fault: Overlap }` at the result gate (`boolean/ops.rs`,
`gate`): the result holds coincident edges on the line whose wedges
overlap. The other five ops build, tier 3 and 3′, as the closed form
says.

`CoincidentWedges` is the typed refusal of a re-pairing the kernel has not
built, so this is a construction gap, not a wrong body.

### Owed

Build `x − y` as the material decides: one edge, the void's crease,
touching the upper part's face along the line, or refuse it before the
gate.

## Merged from lumps-meeting-four-sheets-on-a-line-refuse-line-wedges

Found by PR 5812's claims review (`cleave/flush-partners-at-a-slit-build`),
at ε default, 1e-6 and 1e-12, at rest, turned, and flipped and turned.

### What

- `x` is the cube `[0, 1]³` ∪ the S `[1, 2] × [0, 1] × [1, 2]` ∪ the S2
  `[1, 2] × [1, 2] × [0, 1]`, in either union order: four pieces of
  material meet at `(1, 1, 1)`. `y` is `[−0.5, 2.5] × [−0.5, 1.5] ×
  [0.5, 1]`. `y − x` refuses `CoincidentWedges { fault: Overlap }` on the line
  `(1, 1, z)`, `z ∈ [0.5, 1]`. Main refuses it `ClassificationInvariant`
  ("a fate cut's end lies inside no one piece of its face");
  PR 5812's fate placement moves it on to the result gate.
- The same class on the ringed plate (the plate less the pyramid
  lying under its top): `y` less two boxes flush under the top that
  touch along the edge `x = tip.x, y = tip.y` at the ring's tip,
  `[1, tip.x] × [0.5, tip.y] × [0.3, 1]` ∪ `[tip.x, 2.2] × [tip.y, 1.8] ×
  [0.3, 1]`. `y − x` refuses `CoincidentWedges` `Overlap` on that edge, on
  main and on PR 5812 alike.

`CoincidentWedges` is the typed refusal of a re-pairing the kernel has not
built (four sheets meet on the line and the material decides which
pair into edges), so these are construction gaps.

### Owed

Build them as the material decides, or refuse them before the gate.

### A brick's edge along a prism's reflex edge (2026-11-01, `cleave/orbit-readings-read-the-beside-tie`)

The same refusal where one operand's convex edge lies along the
other's reflex edge. `x` is the pinch of
`union_flush_onto_edge_contact` (bricks `[0, 1]² × [0.5, 1.5]` and
`[−1, 0]² × [0.5, 1.5]`, touching along the z-axis); `y` is the
notched prism of
`two_dangling_null_edges_meeting_on_the_pinch_line_build_in_every_op`
stood in the plane `x = 0` and extruded along `+x` or `−x`, so the
reflex edge of its notch runs along the bottom edge `y = 0, z = 0.5` of
the brick it holds. `y − x` refuses `CoincidentWedges { fault: Overlap }` on
that line, from `(0, 0, 0.5)` to `(±1, 0, 0.5)`, at four notches
(−40° to 200°, −20° to 220°, −60° to 240°, −10° to 190°), at ε default,
1e-6 and 1e-12, on main and on the branch alike: the prism's 240°
there less the brick's 90° is two wedges, 40° and 110° at the
−40°–200° notch, which do not overlap. The other five ops build at
their volumes. Pinned as the refusal it is by
`union_flush_onto_edge_contact::two_dangling_null_edges_meeting_beside_the_pinch_line_build_in_all_but_one_op`.

Priced H on 2026-12-24, when the two rows above were merged in: one re-pairing in the join has to build all three families of witnesses.

## P1: a plain cut on a curve reaches it (SECTARMS, 2026-12-29)

SECTARMS asks for this one. The first curved witness is an ordinary cut that refuses: the lens of two balls of
radius 0.806225774829855 (`√0.65`) about `y` = 0.1 and 0.3, less the cone about `y` of base radius 0.8 at `y` = 0.2 with its
apex at 1.2. The lens's crease is the cone's rim. It refuses `CoincidentWedges { fault: Overlap, run: Curve }`, in
both orders of the meet, with the balls poled on `x`, `y`, `z` or aslant, at ε 1e-6, 1e-9 and 1.37e-12.

The answer is **two solids that touch along the crease**, the circle of radius 0.8 at `y` = 0.2:

- the cap below it, between the cone's base and the upper ball: volume 0.894404629;
- the crescent above it, outside the cone and inside the lower ball: volume 0.245234853.

Of the four sheets there, the join pairs the two balls' as one edge and the cone's two as the other. The
material pairs the upper ball's with the base, and the lower ball's with the cone's side.

The second is two such balls about `y` = 0.6 and 0.8 united, less the tube of radii 0.3 and 0.8 from `y` = 0.2 to 0.7.
Both are pinned as the refusal by `crates/sweep/tests/the_result_gate_reads_a_curves_wedges.rs`. Of the 20,015
results of SECTARMS's probe set at ε 1e-9, 113 are of this kind, all of them differences; 45 of those were built
wrong until the result gate read curves.

## Built (2027-01-02, `cleavetail/four-sheets-pair-by-material`)

`boolean::sheets::pair_by_material` pairs the sheets on the body the zip leaves,
on the path with a seam and on the one without, by one rule on a line and on a
curve (`census::sheet_pairs`): each sheet where material begins with the next
one round, where it ends. Every witness above builds at its closed form, tier 3:

- the slit whose partner ends inside it: `a_keel_on_the_floor_subtracts_as_a_slit::the_slits_sheets_are_paired_where_a_partners_edge_ends_inside_it`;
- the box over the ringed top, the two boxes at the ring's tip and the short
  groove: `a_ring_crossed_along_its_line_places_its_germs_apart::four_sheets_on_the_rings_line_are_paired_by_the_material`;
- the lumps: `a_keel_on_the_floor_subtracts_as_a_slit::four_lumps_about_a_line_leave_the_material_s_edges`;
- the brick along the prism's reflex edge: `union_flush_onto_edge_contact::two_dangling_null_edges_meeting_beside_the_pinch_line_build_in_every_op`;
- the lens less the cone, and the two balls less the tube poled off `z`:
  `the_result_gate_reads_a_curves_wedges`.

Those on a line pass tier 3′. Those on a circle are two solids that touch along
it with no edge–edge record, and fail 3′ as every such pair does
(`work/heldrecords/a-union-touching-along-a-coincident-rim-records-only-its-vertex-pair.md`).

Left: `an-edge-that-runs-past-anothers-end-keeps-its-sheets-there`.
