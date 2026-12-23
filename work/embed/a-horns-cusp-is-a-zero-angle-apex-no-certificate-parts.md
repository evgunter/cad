---
id: a-horns-cusp-is-a-zero-angle-apex-no-certificate-parts
kind: issue
title: A horn's cusp is a zero-angle apex its sheet faces meet at tangent to the axis: the engine refuses every pair holding it, structurally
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

## 2026-12-23: what a cap and the sheet share at the cusp, and a reading (EMBEDGATE)

Diagnosed on the merge of main into the gate with PR 9876's rim. The
probe is `probes/horn-cusp/reading.patch`; no reading here is built.

**What they share.** The cap is a plane through the axis. It meets the
sheet along their shared meridian, which runs into the cusp tangent to
the axis. The sheet's directions at the cusp are that one ray. Off the
meridian the sheet is on one side of the cap's plane for a turn's
distance of less than `π`: its distance from the plane is
`ρ(v)·sin(u − u₀)`, with `ρ ≥ 0` and zero only at the cusp.

**Main's newer readings do not reach it** (read from the code). PR 9701
adds tests. PRs 9713 and 9718 place and close pieces between edges the
faces do not share, and do not present a face. `singular_ends` still
reads no end for a vertex at both of a sheet's apexes, so the sheet is
`Structural` at the cusp. Its comment that no built body asks such a
cell is false for these lunes.

**What is missing for a cap against the sheet, at turns up to `π`, is
local.** Two readings, and neither alone is enough: with the first
alone the pairs still spend their budget.

1. *The end.* The cusp is the end, or ends, the face's stored `v` extent
   reaches, decided as a parallel at the point already is.
2. *The side.* Beside the collapsed side, `sign_on` reads the sheet's
   mixed derivative, or its `v` derivative. Both carry `ρ′(v)`, which is
   zero at a horn's cusp, so their enclosure holds zero at every depth.
   The zero is a common factor. Against a plane holding the axis, the
   sine across a meridian is exactly the plane's normal on the parallel's
   direction, at every `v` off the cusp, and the sign of the sheet's
   distance is the normal's on the radial direction.

With both, each pair asked alone at 4,096 cell pairs, at turn 2:

| pair | today | with both |
|---|---|---|
| the horn's circle, cap × sheet | budget, 4,095 splits, 5 s | embedded, 116 and 144 splits, 0.3 s |
| the needle with its arc through 1.2, cap × sheet | not asked | embedded |
| the needle from above and below, cap × sheet | budget, 4,095 splits, 8 s | refused after 83 to 94 splits, 0.3 s |

At turn 0.5 every pair of the needles certifies. What refuses the
needles at 2 and 3 is their rim's corner, not the cusp:
`work/embedgate/a-cell-one-rounding-past-a-sheets-rim-at-its-meridian-corner-reads-local-at-every-depth.md`.
ε unset, 1e-6 and 1e-12 read alike at turn 2.

**Two contacts at the cusp are left.**

- *Turns past `π`.* The sheet then runs to the far side of the axis from
  a cap, at `u₀ ± π`, where the cap's plane does not part them. At turn
  3.6 the refused cells are there, about 1.4e-5 up the axis from the
  cusp: the faces are within ε of each other, though the cells do not
  hold the cusp. The probe refuses each such cap × sheet pair, at turns
  3.6 and 5. A plane through the axis square to the cap's would part
  them, with both faces zero on it only at the cusp.
- *The horn's two caps.* They share only the cusp, and both have the
  axis for tangent there: two edges leaving a vertex along one ray, the
  body's own tangency. They refuse at `Vertex(1v1)`, `Departure`, at
  every turn asked (0.5 to 5), with and without the probe. This is what
  is left of `a_horns_cusp_revolved_part_way_is_its_lune` once the sheet
  is read. A plane through the axis between the two caps would part them,
  each cap leaving it at second order.

**Whether it is a fork.** The design reads orders one and two, and says
a zero a chart makes where it collapses a side is no order of contact
(`docs/DESIGN.md`, `[topology.tiers]`, "A side, and the order it is read
at"). Under it the cap against the sheet needs no new ruling. The two
caps need a fact of the vertex: tier 3's reading of the two arcs' tie
there, or a refusal naming what it lacks. Whether tier 3 already holds
that tie was not checked.

**Not checked.** The probe's rate beside the collapsed side is not what
the band should lever. No crossing body was asked of the reading, so
that it certifies nothing invalid rests on the argument above.
