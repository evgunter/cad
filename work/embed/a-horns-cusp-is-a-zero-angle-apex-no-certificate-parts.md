---
id: a-horns-cusp-is-a-zero-angle-apex-no-certificate-parts
kind: issue
title: A horn's cusp is a zero-angle apex: its two caps, and two sheet faces, meet there tangent to the axis and no reading parts them
status: open
opened: 2026-11-25
priority: P2
cost: H
refs: [a-spindle-sheet-or-an-approximated-face-has-no-window-in-the-injectivity-engine, the-second-order-arm-certifies-a-declared-wedge-0-edge]
---


## Finding

Found by lane `embedwalk-spindle` (2026-11-25), giving a spindle sheet
its window and by-kind discharge in the injectivity engine.

A spindle sheet's apex is a conical point of half-angle
`atan(√(r² − R²)/|R|)` (`geom::Surface::Spindle`'s docs), zero on the
horn (`R = r`), whose two apexes are its one cusp. Two sheet faces
meeting there (the needle tip's two π-bands) meet tangent to the axis,
so no first-order separator parts a cell pair at the cusp at any depth.
At an earlier stage of PR 7769, a reading that took the cusp as the
one end the face's stored extent reaches, and read it as a collapsed
side, spent the whole budget (`Budget { stop: Pairs { max_cell_pairs:
65536 } }`, 60 s an ask).

At its head the needle's pair refuses at the root, with no split:
`Uncertified { a: 3v1, b: 4v1, shared: Edge(2v1), arm: Departure }`,
the two π-bands' shared meridian. It refuses the same whether
`topo::injective`'s `singular_ends` reads a vertex at both of a sheet's
apexes as no one end of the face's `v` (as at head) or as both ends,
so no cell beside the cusp is ever asked. That site is recorded as
reached by no built body
(`work/embedwalk/three-refusal-sites-of-the-embedding-ask-are-reached-by-no-built-body.md`).

Asks it refuses at the gate (2026-11-25): the needle tip
(`sweep::all the_football_revolves::a_horn_reached_at_its_cusp_from_one_side_is_a_needle_tip`,
two), the lower needle (`the_wide_apples_and_the_lower_needle_mesh_and_measure`,
three), a bullet's band closed by a rim
(`a_sheet_faces_boundary_encodes_its_side_where_a_rim_closes_it`, one),
and a horn's cusp revolved part way (`a_horns_cusp_revolved_part_way_is_its_lune`,
two). The part-way cusp's caps meet its sheet at wedge 0 as well
(`arm: SecondOrder`, four asks).

What would read it: a certificate of second order at a point, the
sheets' contact at the cusp being the meridian circle's tangency to the
axis; the edge's analogue is `the-second-order-arm-certifies-a-declared-wedge-0-edge`.
Pinned refused, never embedded: `sweep::all self_intersection_proves_injectivity::bodies_on_a_spindle_sheet_hold_by_kind_at_both_scalars`.

## Note (2026-11-25, LATHE, PR 7414)

On the one-band revolve the needle tip is one sheet face reaching the
cusp from one side, with no meridian shared between two faces, and the
injectivity ask **holds** at both scalars, its sheet face against itself
discharged by kind (`topo::injective`'s premise: a horn's face meets
itself only where it reaches the cusp from both sides, which the revolve
refuses). The refusal this row records was the two π-bands' shared
meridian (`arm: Departure`). The row
`self_intersection_proves_injectivity::bodies_on_a_spindle_sheet_hold_by_kind_at_both_scalars`
now pins the needle holding beside the lemon and the apple. The cusp
between two faces still has no certificate; a body that puts two faces
there is what this row is about.

## Measured on the gate's landing census (2026-12-15)

The EMBEDGATE landing census of the at-rest gate covered the `sweep::all`
tests that PR 9341's closure run (run 49464544852) never reached. Each
test below is green on main `adb627477f` and red on `embedgate/gate`
`9c2e89f274`, run in CI's closure config (`--profile ci`, opt-level 1).
So each one is a **gate-landing blocker**. The pair was read off the
refusal. Kinds and edges come from a probe that was measurement only,
at the gate's refusal, on the first refusing body. This row's priority
is left as it is.

All five `the_football_revolves` rows are gate-landing blockers. They
refuse at the revolve's finish:
- `a_horn_reached_at_its_cusp_from_one_side_is_a_needle_tip`
  (`crates/sweep/tests/the_football_revolves.rs:81`),
  `the_wide_apples_and_the_lower_needle_mesh_and_measure` (`:424`) and
  `a_sheet_faces_boundary_encodes_its_side_where_a_rim_closes_it`
  (`:569`): `Uncertified { 2v1, 3v1, Edge(3v1), SecondOrder }`.
- `a_horns_cusp_turns_on_the_faces_side_from_above_and_below` (`:1102`,
  "from above"): `Uncertified { 3v1, 4v1, Edge(4v1), SecondOrder }`.
- `a_kill_across_a_closed_meridian_through_a_horns_cusp_has_no_turn`
  (`:1161`): `Uncertified { 1v1, 2v1, Vertex(1v1), Departure }`.

The first three are this row's named asks. The last two are placed
here by family, a horn's cusp, and were not traced.

## 2026-12-23: three of its asks were the rim's (EMBEDGATE)

`work/embedgate/the-end-arm-refuses-a-rim-at-once-for-a-face-stuck-at-a-vertex-off-the-rim.md`.
The needle tip, the lower needle, and the needle
`a_sheet_faces_boundary_encodes_its_side_where_a_rim_closes_it` asks
beside its bullets (which build), were refused at the root on their
disc's tangency to the sheet along the rim. The sheet was stuck at its cusp, off the rim. With the end arm
reading that, they certify, and the cusp is read by kind (the sheet
reaches it from one side).

The horn's lunes revolved part way are still this row's. Their caps
meet the sheet at the cusp, where the sheet is `Structural`, and each
pair holding the cusp now splits until the pair budget is spent, where
the rim refused it at once. The two rows run long until the cusp is read
(slow set; local, CI's build settings, the finish's 65,536-pair budget):

| row | default | 1e-6 | 1e-12 |
|---|---|---|---|
| `a_horns_cusp_turns_on_the_faces_side_from_above_and_below` (stops at its first lune) | 319 s | 284 s | 289 s |
| `a_horns_cusp_revolved_part_way_is_its_lune` | 336 s | 291 s | 293 s |

Taken again at the default ε, each alone, on the same box later that day:
178 s and 181 s. The box's load moves these by about two.

Measured at the cusp, on the lune from above with the rim read (a probe
on `first_order`'s stuck exits):

- 22,791 departure fallbacks with a face unpresented, essentially all
  of them cap × sheet (`1v1` or `2v1`, planes through the axis, against
  the sheet `4v1`), at the cusp `1v1` (the shared meridian and the cusp
  vertex) or beside it.
- The sheet is `Structural(Vertices([cusp]))` in every one: no chart of
  it reads the corner at the cusp.
- The cap is presented. `against` (`unsigned_against`, `unsigned_by_row`)
  finds no unsigned vertex on it, so `stuck_together` does not fire and
  the pair falls to `Split { Departure }`.
- The exits that read a pair with one face unpresented, and so could
  still certify it deeper: the end arm (`second_order_edge`, with the
  unpresented face as the carrier), `notch_apart`, `seam_parted`, the
  pencil, and on `embedgate/pinned-two-face-pair` `grown_to_arc` at
  `departure`'s head. A faster refusal would only refuse a valid body
  sooner; what the lunes need is a reading of the sheet at the cusp.

## 2026-12-23: a cap and the sheet are parted at the cusp, short of half a turn (EMBEDGATE)

**What they share.** The cap is a plane through the axis. It meets the
sheet along their shared meridian, which runs into the cusp tangent to
the axis. The sheet stands off the cap's plane by `ρ(v)·sin(u − u₀)`,
with `ρ ≥ 0` and zero only at the cusp.

**Two readings, needed together** (`topo::injective`):

1. *The end.* `singular_ends` reads a vertex at both of a sheet's apexes
   as the end, or ends, the face's stored `v` extent reaches.
2. *The side.* `sign_on` read the sheet beside its collapsed side by a
   derivative carrying `ρ′(v)`, zero at a horn's cusp, so its enclosure
   held zero at every depth. `BesideApex` reads the same side with the
   radius cancelled. Across a meridian the sine is the plane's normal on
   the parallel's direction, exactly. From the cusp alone the side is the
   normal's on the radial direction, the sheet curving off the plane at
   second order, levered as a sagitta at the pair's extent. It asks that
   the rectangle lie on the sheet, beside one apex and clear of the other,
   and that the plane's value along the axis over it be within ε.

The third thing in the way was the needles' rim, not the cusp:
`work/embedgate/a-cell-one-rounding-past-a-sheets-rim-at-its-meridian-corner-reads-local-at-every-depth.md`.

`a_horns_cusp_turns_on_the_faces_side_from_above_and_below` now passes at
ε unset, 1e-6 and 1e-12, in 0.8 s where it spent the budget. Rows:
`topo::injective`'s `beside_apex_rows`, and in `the_football_revolves`
`a_cap_is_parted_from_the_sheet_at_a_horns_cusp_short_of_half_a_turn`.
Measured once on the whole walk, with a cap read leaned into the needle's
sheet by 0.01: without the check of the plane's value along the axis it
reads `Embedded`, and with it, crossing. That row is not kept: the cap
shares a crease with the sheet, and a separator through a shared edge
holds both faces to it by the edge's key, which a moved cap breaks
(`topo::test_support::embedded_with_a_face_moved` panics there).

**Two contacts at the cusp are left.**

- *Turns past `π`*, no test but its own row:
  `past-half-a-turn-a-horns-sheet-is-behind-its-cap-at-the-cusp-and-no-reading-parts-them`.
- *The horn's two caps*, this row's now, and what keeps
  `a_horns_cusp_revolved_part_way_is_its_lune` red after its two needles
  build. The caps are discs that share the cusp alone, each with the
  axis for tangent there. They refuse at `Vertex(1v1)`, `Departure`, at
  every turn asked (0.5, 2, 3, 3.6, 5). It is the body's own tangency, two
  edges leaving a vertex along one ray, and **tier 3 holds it**: two ties
  at the cusp between the caps' one edge each, one along the axis each
  way, `kappa_rel = 2·sin(θ/2)/r` (0.495, 1.683 and 1.995 at turns 0.5, 2
  and 3), the parting along the chord, the arm 2, and no `horn`. So the
  fact is there, and what is missing is the question's reading of it. In
  the smallest cells traced at the cusp each cap is presented with its
  edge's whole curve for its zero, though the pair shares the vertex
  alone, and no separator signs it. A
  plane through the axis between the caps would have each to one side at
  second order. **`embedgate/pinned-two-face-pair` (PR 10025) reads it**: with that
  branch merged into this one, the caps asked alone are `Embedded` at
  turns 0.5, 2, 3, 3.6 and 5 (23 to 29 splits), and
  `a_horns_cusp_revolved_part_way_is_its_lune` passes whole. So nothing is
  built for them here, and the row closes when both are in.
