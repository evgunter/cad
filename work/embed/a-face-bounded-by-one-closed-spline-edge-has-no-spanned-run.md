---
id: a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run
kind: issue
title: A face bounded by one closed spline edge reads no run from it
status: closed
opened: 2026-11-23
closed: 2026-12-24
pr: 8634
priority: P2
cost: M
---


The embedding question's extent is the narrower face's run from the
shared edge (`geom_brep::BoundaryStations::run_from_edge`), read at the
face's boundary stations. A face whose whole boundary is the shared
edge has every station on it; for a circle, an ellipse and a spiric
oval the spanned bound stands in (`geom_brep::centre_line`,
`wedge_reach::crosses_oddly`: the face meets the line through the curve's
centre). A closed spline rim
(`Curve3::Periodic`, or a clamped spline closed on one vertex) has no
centre the bound can name, so such a face would read a run of about
zero from its rim, and a pair levered at it would not certify. That is
read off the code (`geom_brep::is_centred_oval` admits three kinds),
not measured: no such body has been built and asked.

No body of `crates/sweep/tests/self_intersection_proves_injectivity.rs`
or of the tour's 85 stops builds one (2026-11-23, `embed/verdict-read`:
every loft and duct cap there is bounded by several edges, and reads
its run at the others' middles). A capped tube swept from one periodic
profile is the shape expected to; not built.

The crossing count reads any boundary; what is missing for a spline rim
is the line: one the rim stands off, chosen without a centre.

## Measured (EMBEDWALK, 2026-12-07)

Such a body is built and asked: the tube through the ball of
`a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op`.
The ball's cap inside the tube is bounded by the one closed edge where
the tube meets the ball, which is no conic. Its run from that edge is
a rounding, and the pair's extent (`injective::extent_of`, the lesser
run) reads it: about `1.1e-16` for `A ∖ B`, and `0` to `1.4e-17` for
`A ∩ B` and `B ∩ A`. Traced on main with the departure probe
(`embedwalk/sphere-probe`, `clearance::embedded` of each op's solids at
the gate's budget).

- At depth 39, along that edge, a plane through the shared cell signs
  the cylinder piece positive and the cap negative, each at a rate of
  about `0.6` (`ra(APositive[6.009e-1,6.032e-1],ANegative[6.050e-1,6.106e-1])`).
  `parts` then levers the rate at the extent: `1.34e-16`, which is not
  decided past the band. So the pair splits.
- Every touching pair along the edge reads like that, at every depth,
  so the walk halves the whole edge to the depth floor. `A ∖ B`, each
  of its two solids: **12,889 splits, 1,932 s** (probe runner, traced,
  run 47914614481). It refuses `Uncertified { Departure, Edge }`. The
  ∩ asks refuse the same way at a depth-14 cap (375 splits, 360 s, run
  47904538468).
- Both faces are presented by their rows along the edge
  (`Form::Row`), so the carrier arm signs neither either way. The
  plane is what reads them apart, and the lever is what is missing.

This is the cost the gate's Cylinder/Sphere refusals carry
(`work/embedwalk/a-refusing-departure-ask-spends-minutes-before-it-refuses.md`,
closed; the tube-through-a-ball row there is 353 s). The ringed wall
(`a_ringed_wall_divided_by_a_carried_chord`, 373 s there) reads it too:
its ∩ and `B ∖ A` asks refuse after 381 to 442 splits at a depth-14 cap
on Sphere/Cylinder pairs whose extent is `0` or `2.8e-17` (run
47929651305). The dearest row there, `cylinder_sphere_frame`'s (639 s),
was not traced; its balls cut a cylinder wall the same way. Main asks
no Boolean's result this question; the gate (`embedgate/gate`) does.

EMBEDWALK measured this as the cause of the gate's Cylinder/Sphere
minutes, and recommends raising this row's priority. The decision is
EMBED's. The walk-side option, refusing such a pair early instead of
halving it to the floor, is EMBEDWALK's row
`work/embed/a-pair-whose-extent-no-rate-can-lever-past-the-threshold-is-halved-to-the-depth-floor.md`.

## It blocks the gate's landing (EMBEDGATE, 2026-12-23)

Asked on main (`fe3d7c7853`, default ε, `f64`), these bodies hold a face
whose one edge is the closed section. With the run in the certificate, none
that was run gave a verdict: the turned chart's `B ∖ A` passed
65,000 cell pairs in 335 s and was stopped. On the gate the turned
chart's ∩ ends at `Budget(Pairs)` after 65,533 splits, 617 s, no cell on
the edge certified.

Read with every rate levered at one metre, which is unsound and only
prices the walk once no run gates a cell (PR 8537), every one but one is
`Embedded`:

| test (`sweep::all`) | bodies | verdict, unlevered |
|---|---|---|
| `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_turned_chart` | `A ∩ B`, `B ∩ A`, `B ∖ A` | `Embedded`, 239 to 257 splits, 8 to 9 s |
| `cylinder_sphere_frame::a_ball_across_a_cylinder_wall_wider_than_the_wall` | `A ∩ B`, `B ∩ A`, `B ∖ A` | `Embedded`, 455, 455 and 3,143 splits, 10, 10 and 51 s |
| `a_closed_conic_in_the_partners_face::a_tube_through_a_ball_across_its_wrap_edge_builds_every_op` | `A ∩ B`, `B ∩ A`, `B ∖ A`, both solids of `A ∖ B` | `Embedded`, 156 to 330 splits, 4 to 8 s |
| `a_ringed_wall_divided_by_a_carried_chord::a_wall_holding_one_balls_ring_is_divided_by_the_others_chord` | both solids of `A ∩ B` and `B ∩ A`, one of `B ∖ A` | `Embedded`, 241 to 511 splits, 6 to 8 s |
| the same | the other solid of `B ∖ A` | refuses `Departure` at the root, 0 splits |
| `germ_sphere_no_crossings::a_ball_against_a_cone_face_is_the_section_passs` | ∩ and ball ∖ cone, both orders; cone ∖ ball, both orders | `Embedded`, 169 to 763 splits, 3 to 13 s, with the cone face's region reading its spline edge too |

So five of the six slow tests the gate's landing census could not finish
need this reading. The times hold the edge's readings once a question.

## The cone's bodies need the cone's spline region too (2026-12-23)

Asked with PRs 8537 and 8634 brought up to main `e0bf0052da` (`f64`,
default ε, opt-level 1). The turned chart, wider wall, tube and ringed
wall bodies of the table read as it says without a lever of one metre,
but for the ringed wall's refused solid of `B ∖ A`, which refuses
`Departure` after 602 splits and not at the root.

`germ_sphere_no_crossings::a_ball_against_a_cone_face_is_the_section_passs`
waits on `embedgate/cone-spline-region` as well, the reading its line of
the table names. Its ∩ and ball ∖ cone hold a cone face bounded by a
spline, which has no region on main
(`the-walk-drops-no-cell-of-a-cylinder-or-cone-face-a-spline-edge-bounds`),
so the wholeness ask finds no point on it:

| tree | ∩ and ball ∖ cone |
|---|---|
| main `e0bf0052da` | no answer on the first, ∩, in 1,197 s |
| with 8537 and 8634 | no answer on the first, ∩, in about 1,190 s, at 5.3 GB |
| and with `embedgate/cone-spline-region` at `778d145947` | `Embedded`, both orders, 763 and 169 splits, 7 s and 2 s |

With all three, all eight bodies of that test are `Embedded`. They gate
neither PR.

Later the same day: `embed/contact-depth` with `embed/rest-ask-wired`
(`116d3e4184`) and main `06a35bbd0a` merged in reads all eight `Embedded`
with no other branch: ∩ in 797 splits and 11 to 13 s, ∪ in 1,054 and 12 to
14 s, cone ∖ ball in 355 and 4 s, ball ∖ cone in 185 and 3 s.

## Measured (EMBEDGATE, 2026-12-23)

Two more bodies whose kept run is nothing or a rounding, traced on
`embedgate/merge-main-3` at `f64` and the default ε. In each, a carrier
signs the other face, or would at a smaller cell, and `parts` refuses at the
pair's extent (`injective::extent_of`) whatever the cell.

| body | pair | extent | with the run | with `parts` answering yes |
|---|---|---:|---|---|
| a rod in a ball across its wall (`mesh::all` `reach_probes::a_sphere_face_bounded_by_a_spline_section_meshes`, `cylinder ∩ ball`) | cylinder `4v1`, sphere `8v5`, their one closed spline edge `13v1` | 0 | `Budget { Decisions }` after 35,475 splits | `Embedded`, 247 splits |
| the 100° sector of a rod of radius 1e-6, a hundred units out (`sweep::all` `self_intersection_proves_injectivity::a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`) | each cap against each wall, across their arc | 5.6e-15 m | `Budget { Pairs }` | `Embedded`, 7 splits, at both scalars |

The first is this row's shape. The second is not: its caps are bounded by
two circle arcs. `mesh::all`
`quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale`
stops on the first body's pair at a hundredth of its size, and was not run
with the switch.

**PRs 8537 and 8634 take the run out of the certificate**, which is what the
last column stands in for: a switch on `embedgate/budget-runs-measure`
(`PROTO_NOLEVER`) that skips `parts`' test, not a run of those branches. The
rod's test pins today's refusal of that pose, and turns with them.

## Closed (2026-12-24)

The certificate reads no run, so a face with none loses nothing. The bodies
tabled above read `Embedded` with PRs 8537 and 8634 in.
