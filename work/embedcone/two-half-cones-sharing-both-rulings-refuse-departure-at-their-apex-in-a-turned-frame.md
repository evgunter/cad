---
id: two-half-cones-sharing-both-rulings-refuse-departure-at-their-apex-in-a-turned-frame
kind: issue
title: Two half-cones that share both rulings refuse Departure at their apex once the cone is built in a turned frame: a cell holds both rulings as zero sides, or the plane through both signs one face only
status: closed
opened: 2026-11-21
priority: P0
cost: M
closed: 2026-12-08
refs: [the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex]
---


## Finding

From the second fix pass of PR 7115 (EMBED, lane pole, 2026-11-21 and
22), tracing what refuses in the review's turned-frame sweep
(`self_intersection_proves_injectivity::review_sweep_delta_shapes`)
once a cone's apex is placed and its meridians run on to it.

**Population.** Five cone tips, each on the plain sketch plane and on
three planes turned about a generic axis and moved (`turned_plane`),
each as a revolved body and as its axial-door cavity: 40 cone cases,
f64. The same sweep holds 12 ice-cream cones (a cone under a sphere
cap) on the plain and the first two turned planes, as body and cavity:
24 cases. Every plain-frame case holds on every main below, and so do
all 120 of the review's plain-frame sweep.

**Which turned cones refuse moves with main, with PR 7115's reading
unchanged.** Refusing cone cases of the 40, on PR 7115 over each main
(discharged / refused / splits):

| case | main `dc7059c445` | mains `94b6b284e`, `c3ffedeb2` (carrier frames in) | main `ae076e050` (PR 7120 in) |
|---|---|---|---|
| turned 1, `y0 = 0.3`, `(0.013, 0.9)`, apex down, cavity | 9,043 / 439 / 9,476 | 9,088 / 439 / 9,521 | 8,474 / 427 / 8,895 |
| turned 2, the same, cavity | `Budget(Pairs)`, 53,208 / 12,328 / 65,530 | `Budget(Pairs)`, 53,207 / 12,329 / 65,530 | `Budget(Pairs)`, 53,157 / 12,379 / 65,530 |
| turned 1, `y0 = 0`, `(20, 50)`, apex up, body | 39,304 / 17,479 / 56,777 | 37,763 / 12,271 / 50,028 | holds |
| turned 1, the same, cavity | 39,333 / 17,479 / 56,806 | 39,333 / 17,479 / 56,806 | holds |
| turned 2, `y0 = 101.3`, `(0.37, 2.3)`, apex up, body | 10,625 / 3,161 / 13,780 | 10,625 / 3,161 / 13,780 | holds |
| turned 2, the same, cavity | 10,652 / 3,161 / 13,807 | holds | holds |
| turned 3, `y0 = 0`, `(1, 1)`, apex up, body | holds | holds | 32,408 / 18,250 / 50,652 |
| turned 3, the same, cavity | holds | holds | 32,417 / 18,256 / 50,667 |
| turned 3, `y0 = 1.7`, `(1, 1)`, apex down, body | holds | holds | 32,186 / 18,248 / 50,428 |
| turned 3, the same, cavity | holds | holds | 32,045 / 18,244 / 50,283 |

Every refusal but the `Budget(Pairs)` one is
`Uncertified { Departure }` on the two half-cones across a shared
ruling. On main `ae076e050` the unit cone's and the slender cone's
verdicts on each turned plane are the same at ε 1e-9, 1e-6 and 1e-12;
the small cone's were read at the default ε alone.

On main `a3d5ce89c` (2026-11-22, 577 commits on) every case in the
last column reads the same, at the same receipt.

On the landing train (`origin/embed/wave3-land` at `f06547ccf`, merged
into PR 7115 on 2026-11-23) the same six cone cases refuse and no other
of the review's 68 turned cases does: the sixteen turned ice-creams
hold there, by the plane through the pair's one shared vertex
(`embed/apex-separator`), which does not part these half-cones. The
splits are unchanged; the receipts count one refusal, since the ask
ends at its first finding (turned 1: 6,567 / 1 / 6,681; turned 2:
`Budget(Pairs)`, 47,039 / 1 / 65,530; turned 3: 25,153 / 1 / 50,652,
25,154 / 1 / 50,667, 24,925 / 1 / 50,428, 24,795 / 1 / 50,283). The far
probe's one refuser is still `Budget(Depth { 40 })`, at 1,040 / 1 / 1,065.
The turned-3 unit cone, which held until PR 7120, has a row of its own:
`work/embedwalk/the-unit-cone-on-a-turned-plane-held-until-the-windows-came-from-covers-and-refuses-departure-since.md`.

**The verdict moved with ε too, on an earlier main.** On `c3ffedeb2`
the unit cone on the first turned plane held at the default ε and at
1e-12 after 10,507 splits and refused at 1e-6
(`Uncertified { 1v1, 2v1, Edge(4v1), Departure }`,
10,633 / 41 / 10,668, exit B below in 6,190 cell pairs). On `ae076e050` it
holds at all three, in about 5,200 splits. The plain-frame unit cone
holds in 173.

**Not this row's: the ice-cream cones and turned balls.** On
`dc7059c445` two ice-cream cases refused (turned 2, `y0 = -2.9`, body
and cavity), on their CONE's halves, exits B and C below. Since main's
carrier frames, all 16 turned ice-creams and every turned ball refuse
on their SPHERE cap's halves (`1v1`, `2v1`, 4 to 6 cells refused),
which is
`a-balls-seam-meridians-in-one-bracket-are-not-one-plane-so-its-pole-refuses-at-interval`.
They held with PR 7115 before the carrier frames; with main's own
`injective.rs` they run out of pairs, the pole unplaced.

Each refuser's apex is placed in every cell that holds it: the apex's
collapsed side is among the clips, and the extents end at `0`.

## Trace

The pair is always the two half-cones, which share BOTH rulings and
the apex vertex. The cells are at the apex. Counts are of one run.

- **A. `zero_of` reads `Local` at the apex.** Its last arm, with the
  cell's clips the face's two meridians, `XLo` and `XHi`, both shared,
  with or without the apex's side: 64,393 `Local`s on the turned-1
  `(20, 50)` body (`dc7059c445`), 37,049 of them with the two meridians
  alone. A cell at the apex is small in space while it spans the
  half-cone's whole `u`, and it is not split in `u`. On the turned-3
  unit cone (`ae076e050`): 58,517 at the last arm and 32,332 at the arm
  where a shared vertex is no one corner of two clips.
- **B. The plane through both rulings signs one face only.**
  `departure` reaches its last `split` with both faces presented, one
  by its ruling's side and the other by the corner of its ruling and
  the apex's side. `planes_through` gives the one plane through the two
  rulings (`n = d × e`), and `sign_on` reads `Some(Negative)` on the
  first face and `None` on the second. 9,547 times on the turned-2
  `y0 = 101.3` body (`dc7059c445`), down to cells `6.8e-4` by `1.5e-3`.
- **C. Two rulings near and no vertex.** In 6,707 cell pairs of the
  same run both rulings are in the shared cell and the apex vertex is
  not, both faces are presented by a side, and `planes_through` has no
  plane: its two-line arm needs a shared vertex in the cell.
- **D. `vacuous` reads `Local`.** On the turned-2 small cone's cavity
  35,823 `Local`s are `present_chart`'s "outside every near line and
  not vacuous" arm, which is
  `vacuous-reads-a-cell-at-a-corner-local-at-every-depth`.

Traced cases: the turned-1 `(20, 50)` body (A); the turned-1 small
cavity (A, B, C); the turned-2 `y0 = 101.3` body (B, C); the turned-2
small cavity (D, then A, B, C); the turned-2 ice-cream's cone (B, C);
the turned-1 unit cone at ε 1e-6 (B, A); the turned-3 unit cone (A).
The cavities beside a traced body are not traced.

**Against the plain frame.** The `y0 = 101.3` cavity in the plain frame
holds at 367 / 0 / 361. Its trace shows B's reading 34 times, resolved
by a smaller cell, and C never.

**A fifth exit, the same on main: `Budget(Depth { 40 })`.** The
review's `review_probe_far_witnesses` puts four cone tips a hundred
units off the origin, along the axis, across it, and on a plane turned
and moved (100, -70, 30), each as a body and a cavity: 24 cases at
f64. On main `ae076e050` with PR 7115, 23 hold. The slender cone's
(`r = 0.37`, `h = 2.3`, apex up) cavity on the turned and moved plane
refuses `Budget(Depth { max_cell_depth: 40 })` at 3,095 / 486 / 3,575,
which is none of A to D, and it refuses identically with main's own
`injective.rs`. Its exit is not traced. (With main's own code 17 of
the 24 hold; why each of the other six refuses there is not traced.) At ten
thousand units the revolve itself refuses every case,
`OutsideSessionBox`.

**Not traced:** why a turn, or a change elsewhere in main, moves a cone
between holding and refusing. The two rulings' stored frames are
rounded in a turned frame, and the half-cones' shared meridian is
stored a rounding apart on the two faces; whether that is the cause is
not measured. PR 7120 changed how a face's boundary box is built, which
changes which cells are near which edges.

## What is needed

A reading of two faces that share two straight edges through one
singular vertex, which holds in any frame and does not turn on which
cells the walk happens to visit. A plain cone that refuses is a body
the at-rest gate would refuse at its door, hence P0.

Pinned: the cones that hold in
`singular_points_hold_far_from_the_origin_and_in_turned_frames`, the
third plane's unit cone among them since `embedwalk/unit-cone`. A pin
that goes red on a later main is this row's evidence, not a regression
of the pole and apex reading.

## Evidence from EMBEDWALK: the turned windows reached past the apex

Lane `embedwalk/unit-cone` (on main `e74caf6479`; the trace is on
`work/embedwalk/the-unit-cone-on-a-turned-plane-held-until-the-windows-came-from-covers-and-refuses-departure-since.md`).
A half-cone's `v` window was the slant of its boundary's WORLD box, so
in a turned frame it reached past the apex into the other nappe, by
`0.11` to `0.6` on the unit cone, and how far moved with each main's box
reading. With main's `injective.rs` unchanged, the turned-3 unit
cone's verdict follows that reach: it holds with the window ending at
the apex (or `1e-12` past it) in about 250 splits, holds to a reach of
`0.4`, and refuses `Departure` at `0.5` and `0.6`. So "which cells the
walk happens to visit" was, for these cones, where the window put the
apex inside a cell rather than on its side.

`window_of` now reads the slant (and every affine chart coordinate) off
the boundary pieces' supports along the axis, which end at the apex
within rounding. On the review sweep's 68 turned cases at f64
(`review_sweep_delta_shapes`), main against the branch:

- the four turned-3 unit-cone cases hold, at 247 / 273 / 268 / 269
  splits (refused at 50,652 / 50,587 / 50,735 / 50,334);
- every other turned cone and ice-cream that held still holds; the
  unit cone and the `(20, 50)` cone drop from 1,000 to 6,000 splits to
  under 360, the turned ice-creams from up to 9,646 to under 800;
- the two small `(0.013, 0.9)` cavities still refuse as before: turned
  1 `Departure` on `3v1`, `4v1`, `Edge(2v1)` at 6,356 splits (5,852),
  turned 2 `Budget(Pairs)` at 65,530;
- every plain-frame case is unchanged to the split.

`review_probe_far_witnesses`' one refuser is still `Budget(Depth { 40 })`,
at 908 / 1 / 924 (1,040 / 1 / 1,065). The reading's exits A to D are
not touched: the two small cavities are what remains here.

**Still open on this row:** why a cell that straddles the apex reads
`Local` in `zero_of` where a cell that ends at the apex does not. The
window no longer makes such cells by overshoot, but a face whose
boundary meets both nappes, which `window_of`'s own argument allows for,
has a window across the apex and so straddling cells without any.

## Re-measured on main (2026-12-08, embedcone/apex-remeasure)

Main `40a4c3e886`. Evidence: `origin/embedcone/apex-remeasure-measure`
(`measure/embedcone-apex/`; print-only switches, never merged), hosted
`probe.yml` run `48229118607`.

**No body on main builds this row's pair.** A full revolve's wall is one
cone face, so the two half-cones are gone, and so is every pair of cone
faces sharing both rulings. Measured with `tmp_embedcone_row1_probe`
(the face census lists every face pair sharing two or more edges; none
in any case below) and `injective`:

| body | frames | faces | f64 | `Interval` |
|---|---|---|---|---|
| the review's `y0 = 0.3`, `(0.013, 0.9)`, apex down, body | plain, turned 1-3 | plane + one cone | holds, 0 splits | not built |
| the same, its door cavity (the row's two refusers are turned 1 and 2) | plain, turned 1-3 | plane + one cone | holds, 0 splits | not built (`door_cavity` is f64) |
| unit cone, full turn | plain, turned 1-3 | plane + one cone | holds, 0 to 74 splits | holds, same splits |
| unit cone wedge, `θ = 1.5π + 0.01`, `5.5`, `−5.5` | plain, turned 1-3 | three planes + one cone, each plane sharing one ruling | holds, 127 to 300 splits | holds, 141 to 300 splits |

The pinned `a_cone_wedge_past_a_half_turn_is_embedded_at_its_apex` (both
scalars, its own poses) passes, and its 28 gate asks are all `Embedded`.
`a_cut_along_two_rulings_through_the_apex_measures_the_pinched_face` (a
box face through the apex cutting the one cone face along two rulings,
leaving one pinched cone face) builds `t ∪ b`, `b ∪ t`, `t ∖ b` on the
tipped and revolved cones at 15°, 30°, 45°: 28 asks, all `Embedded`.

**The geometry survives with a plane in place of the second half-cone,
and exits A and C are reached on it** (`sweep::all review_5956_r1_probes`,
f64, its own poses only). A plane through the apex cutting the cone along
two rulings, split off with its sliver of cone (`split` by
`topo::test_support::split_plane` at the probes' near-grazing tilts), is a
three-face piece whose plane face holds both rulings and the apex:

- **A, `zero_of`'s last arm, two zero sides on one axis.** `r1_apex_down`:
  cone `3v1` cell `u ∈ (0, 3.83e-4)`, `v ∈ (0.95947, 0.95996)`, the
  face's whole `u` width (`0` to `4.0e-4`), against plane `5v1` presented
  in two pieces (`Side(YLo)` each). Operands: `zeros = [XLo@0 e[0],
  XHi@4.0e-4 e[2]]`, `loose = []`, `near_e = [0, 2]`, `near_v = []`.
  `Budget(Pairs)`, 35,747 / 1 / 65,530, 65,530 last-arm `Local`s in the
  ask. `r1_other_half_angles`: the same on cone `2v1` `u ∈ (3.13852, π)`,
  zeros `XLo@3.14044 e[2]`, `XHi@π e[1]`, `Budget(Pairs)` 42,622 / 1 /
  65,530, 40,312 last-arm `Local`s.
- **C, two rulings near and no vertex.** The pair shares both rulings,
  the apex is in neither cell's reach (`near_v = []`), the plane is
  presented as its two-line corner in two pieces and the cone by its
  apex side or with no zero; `planes_through` gives no plane.
  `Uncertified { shared: Vertex(apex), arm: Departure }` at depth 40, asks
  refused (each ask ends at its first refusal):
  `r1_apex_down` 8, `r1_other_half_angles` 3, `r1_partial_windows` 21,
  `a_plane_through_a_30_degree_cones_apex_cuts_its_closed_forms` 2,
  `…45_degree…` 1, `r1_a_wedge_over_a_half_turn_splits_through_its_apex_without_panicking` 1.
- **B moves.** Where the apex IS in reach (`near_v = [apex]`), the one
  plane through both rulings now signs NEITHER face (`(None, None)`),
  where the row had it sign one: `r1_apex_down` 8, `r1_other_half_angles`
  7, `r1_partial_windows` 2, `r1_a_cone_on_a_cylinder` 7.
- D (`vacuous` `Local`) is not seen.

`singular_points_hold_far_from_the_origin_and_in_turned_frames` is
unchanged on main (green in CI). Not re-run: the far probe
(`review_probe_far_witnesses`), mirrored and non-dyadic poses.

**Disposition: answered as filed; narrowed in substance.** No body puts
two half-cones on both rulings, and every body the row named holds. What
remains is the same reading on a plane and a cone sharing both rulings
through the apex, which is row 3's shape B (measured there, same runs);
the row's exits A and C live on in that pair and nowhere else measured.

## Closed (2026-12-08, EMBEDCONE orchestrator)

Answered as filed: no body on main puts two cone faces on both rulings
through an apex, and every body this row named holds (the section above).
The geometry that survives, a plane holding both rulings through the apex
(exits A, B as `(None, None)`, and C), is measured as shapes B, B′ and S of
`the-apex-census-rows-that-still-refuse-read-cells-short-of-or-off-the-apex`,
which carries it.
