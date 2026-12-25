---
id: the-box-test-and-curved-faces-read-a-cells-carrier-where-its-faces-part-is-asked
kind: issue
title: The box test and curved faces still read a cell's carrier where the face's part is asked
status: open
opened: 2026-12-07
priority: P3
cost: M
---


## Finding

E7's self-intersection scope (2) asks that non-touching cells **of M**
have images at positive distance, and a cell of M is a face's part of
a chart rectangle. PR 8707 reads that part on the distance path for
plane faces under the injectivity question only
(`crates/topo/src/clearance.rs:5129`, `parted_on_faces`, through
`LocalMemo::part` at `crates/topo/src/clearance.rs:2971`, which reads
no part off a plane at `:2984`). Two readings still take the cell's
whole carrier rectangle where the face's part is what is asked:

- **The box test**, `crates/topo/src/clearance.rs:2598`: `separation`
  of the two cells' carrier enclosures. The support test after it reads
  the parts, and no measured refusal needed the box, so this one is
  latent.
- **Curved faces' cells**: `Hull::of` (`crates/topo/src/clearance.rs:5238`)
  reads the carrier's net or mean-value form over the whole cell. A
  curved presentation's rectangle is not the hull of its corners'
  images, so `injective::plane_part_corners`
  (`crates/topo/src/injective.rs:3301`) does not extend as it stands.
  The merged-gate census's Plane/Cylinder and curved depth rows
  (`budget-refusals-on-valid-bodies-at-the-merged-gate`) are untraced,
  and a corner of a curved face near another face across crossing
  carriers would refuse at depth as the fin crown did.

The metric questions (`clearance ≥ c`, `min_separation`'s bracket) read
no parts either; their two sides may be in two frames, and a part is
read in its body's frame.

## Measured on main (2026-12-10, the residue trace)

Evidence from the residue trace of
`embedwalk/budget-refusals-on-valid-bodies-at-the-merged-gate`. The gate's
ask runs on main `e4ad0b1383`, logged and passed. Each refused pair carries
its trace: path and split reason, both cell regions, what `parted_on_faces`
read, the shared set and both cells' `Local`, and the two carriers sampled
over the cells (`embedwalk/residue-trace-probe`, MEASUREMENT ONLY).

These are the refusals the finding predicts: a corner of a curved face
across crossing carriers. In each, a curved face's cell beside the other
face is read as its whole carrier cell. The pair goes to the distance path,
the carriers' samples over the two cells come within a small fraction of
a cell, and the pair halves to `Budget(Depth)`. Traced in runs
48540071534, 48543410160 and 48545622206:

| test (`sweep`) | faces | angle | shared | read |
|---|---|---|---|---|
| `review_arm_vs_reach_probes::review_curved` | Cylinder `6v1` / Plane `9v1` | 90° | an edge | cylinder `Inside`, read whole; plane a part of 4 corners; nearest 4.1e-6 at cells 2e-4 |
| `review_6020_seam_probes::review_6020_seam_poses` | Plane `4v1` / Cylinder `7v1` | 90° | a cell | nearest 8.8e-6 at cells 2e-3; parts not read (the run timed out) |
| `a_split_through_a_wrap_edges_vertex::a_boolean_through_a_strut_vertex_keeps_one_face_where_the_piece_goes_round` | Cylinder `2v1` / Plane `5v3` | 111° | an edge | both read whole (plane `Inside`); nearest 7e-4 at cells 8e-3 |
| `band_turn_overrun_fillet::the_sweep_builds_every_convex_overrun_at_the_probes_closed_forms` | Cylinder `5v3` / Plane `8v1` | 30° | an edge | nearest 2.2e-4 at cells 5.6e-3 |
| `band_mixed_chain_across_a_cut::a_chamfer_band_crosses_a_posts_cut_as_one_face_at_interval` | Plane `1v1` / Cylinder `5v1` | 90° | a cell | Interval; nearest 2.2e-6 at cells 2.5e-3 |
| `band_mixed_chain_across_a_cut::a_fillet_band_crosses_a_posts_cut_as_one_face_at_interval` | Plane `1v1` / Cylinder `5v1` | 90° | a cell | the same pair as the chamfer row |
| `reach_wall_chord_rows::a_vertex_on_a_curved_face_is_confirmed_by_its_trim` | Cylinder `3v1` / Plane `6v1` | 125° | nothing | cylinder `Inside`, read whole; plane a part of 8 corners; nearest 8.6e-5 at cells 2.5e-3 |

The chamfer sibling `band_turn_overrun_chamfer::the_sweep_builds_every_convex_overrun_at_the_probes_closed_forms`
made 972 asks and refused none on a budget.

## Measured on the inflection ruling (2026-12-10, lane junction-trace)

Measured on `embedwalk/junction-trace-probe` (MEASUREMENT ONLY): main
`2ec87308a4` with the gate's ask logged and passed. The distance-path
pairs are logged at depth 24 and at the floor, for refusing asks only.
Hosted probe run 48581642102.

`sweep` `a_box_along_a_fillets_line_arc_junction::a_box_along_an_inflection_ruling`
refuses `Budget(Depth)` on 4 asks at Cylinder `6v1` / Plane `10v5`
(two at rest, two turned). At the floor:
- the cylinder's cell is `u ∈ [0, 0.00307]` at `z ∈ [0.5, 0.5005]`. It
  holds the inflection ruling's two lines and their vertex `25v1` at
  `(0.8, 1, 0.5)`, and is read whole: its enclosure is
  `x ∈ [0.79939, 0.8]`, `y ∈ [1, 1 + 9.4e-7]`.
- the plane `z = 0.5` holds the line `y = 1` and does not hold `25v1`.
  It is read as a part of 4 corners, `x ∈ [0.79932, 0.79980]`,
  `y ∈ [0.99951, 1]`.

`Near` is empty. The concave wall stands `(x − 0.8)² / 0.4` off
`y = 1`, about `1e-7` at the part's end. The cylinder's whole cell
reaches `y = 1` over the part's columns, so the gap is not seen.

The row is banded P1. The P1 row
`the-inflection-ruling-box-refuses-budget-on-26-asks-untraced` is
parked on it.

## Tried (2026-12-10, PR 8923, closed unmerged)

PR 8923 read a curved face's cell as its face's part on the distance path
(`injective::chart_part_rects`, `Hull::Pieces`). It moved one witness:
`review_6020_seam_poses`, 8 asks from `Budget(Depth)` to
`Uncertified { Departure }`; no witness became `Embedded`. A trace (run
48638536048) shows the other witnesses are held by something else
(`curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`).
Its review found it unsound as built: the lone-curve arm reuses
`face_side_of`, which re-derives the curve's reach with no `nearest` wrap,
so on a periodic row axis with the curve stored a turn from the cell the
part reads empty where the face has points, and `parted_on_faces` parts the
pair with no margin (probe run 48648914840, branch
`embedwalk/curved-part-review-probe`). It also carries the presentation's
ε concessions onto curved faces on the distance path, against
`injective.rs`'s module doc (the joint concession: the distance arm is the
backstop on a curved face) — a posture change to be decided, not slipped in.

Closed for its weak return against those costs. If this is taken up again:
carry `graph_read`'s wrapped reach out on `Curved` rather than re-deriving
it, pin the lone-curve arm on a periodic axis stored a turn off, and decide
the concession posture first. Parked, P2, on the residue row, which is what
holds the witnesses. The box test was split off as
`the-box-test-reads-two-cells-carrier-boxes-where-their-faces-parts-are-asked`
and is merged back here.

## Its trigger fired (2026-12-16, lane `curved-traces`)

The residue row it was parked on,
`curved-witnesses-refuse-budget-with-their-curved-cell-whole-or-unpresented`,
closed today. None of its remaining witnesses refuses on a curved cell
read whole where its part is asked. The two classes left were a
thin sliver's departure, now
`a-thin-curved-sliver-holding-both-shared-edges-is-halved-along-its-length-until-its-cells-are-as-short-as-it-is-wide`,
and a vertex shared alone on the distance path, now
`valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main`.
So this row has no measured witness. It is opened rather than closed:
whether the posture question above is still worth deciding without a
witness is the orchestrator's call.

## Merged from `the-box-test-reads-two-cells-carrier-boxes-where-their-faces-parts-are-asked` (2026-12-24)

The box test is the walk's first reading of a pair, `separation` of the two cells' carrier
enclosures, before `parted_on_faces`. A cell holding a corner of its face is boxed with the
carrier past the corner. The support test after it reads each face's part, so a pair that the
box leaves open is read again. No measured refusal has needed the box to read parts.

Re-banded P2 to P3 (2026-12-24): neither half has a measured witness since 2026-12-16, so what is
left is latent and only refuses.
