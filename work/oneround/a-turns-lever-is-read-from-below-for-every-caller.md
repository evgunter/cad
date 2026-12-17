---
id: a-turns-lever-is-read-from-below-for-every-caller
kind: unit
title: A turn's lever (pcurves::decision::edge_reach, wedge_reach) is read from below for every caller, whatever the caller acts on
status: closed
opened: 2026-11-21
priority: P1
cost: H
pr: 7262
branch: oneround/turn-lever
closed: 2026-12-05
---

`crates/topo/src/pcurves/decision.rs`'s `edge_reach` (and `stored_reach` over it) and `crates/topo/src/wedge_reach.rs`'s `wedge_reach`, `edge_wedge_reach`, `WedgeReach::{reach, edge}` read a turn's lever as the farthest of the carrier's two ends and the two faces' boundary VERTICES from the span's middle (`geom_brep::points_lever_from`). Every point is on the faces, so this is a bound from below on the faces' extent, and every caller takes it.

`crates/geom-core/README.md`, "Float rounding", the lever bullet: "a verdict that claims a definite sign reads the extent from below, one that acts on its Zero reads it from above, and one that acts on every sign reads both and acts only where they agree". So which bound a caller needs depends on how it acts on its verdict, and one door cannot choose for all of them. The shape is a read of both bounds from the geometry the door holds: the points from below and the faces' covers (`crate::cover::face_cover`) from above, in the existing vocabulary (`geom_brep::LeverBounds`, `edge_reach_bounds`). Each caller takes the bound its action needs. That moves verdicts toward refusing wherever a Zero-acting or every-sign caller has been reading from below, so it wants its own differential. The face cover needs a `Band`, and neither door takes one today.

Found by `oneround/lever-sites-topo` (PR 7228), which left both doors pinned in `scripts/gates/lever-doors.counts`.

## The callers, by how each acts on its verdict

These are the production sites in `crates/topo/src`, each classified by reading what it does with each sign. `seqgen.rs` and `splitting/finish.rs`'s test module are `cfg(test)` and are left out. Two callers outside topo are not classified: `step-import/src/adopt.rs` and `sweep/src/blend/surgery.rs`.

Shared consumers:
- **MC**, `geom_brep::must_carry_over_edge` (`dihedral_wedge`, then `tangent_second_order`). The re-asks (`reask_pair`, `reask_chart`) serve every sign. `must_carry_description` serves the tangent side only and refuses Transverse, so it acts on Zero.
- **CERT**, `EdgeCurve::certify`/`recertify` (`run_checks`). Definite sign throughout: Transverse for an intersection, and definite tangent-gap pairing, second order and tube for a tangent one.
- **WV**, `edge_wedge_over_as`. Corner → Crease, Tangent → Seam/End: every sign.
- **JT**, `JointSides::lever` → `singular_turn`. `pcurve_singular_sheet` is definite (Zero refuses `NoLever`). `pcurve_singular_turn` serves on its mark too (a slit's whole turn), so it acts on every sign.

| Caller | Door | Decision | Acts on |
|---|---|---|---|
| `attach::set_face_surfaces_certifying` | `WedgeReach::reach` | CERT | definite sign |
| `attach::vouch_described_move` | `wedge_reach` | CERT | definite sign |
| `attach::reask_on`, `reask_chart_on` | `wedge_reach` | MC re-ask | every sign |
| `boolean::combine::graft_solids_impl` | `wedge_reach` | CERT (recertify) | definite sign |
| `boolean::edge_join::joinable` | `edge_wedge_reach` | `dihedral_wedge`, `tangent_second_order` | every sign, then definite |
| `boolean::join::stands_on` | `wedge_reach` | `bool_rim_face_opposed` | Zero (ends `== Sign::Negative`, so Zero is returned as "not opposed" and acted on) |
| `boolean::route_rim` (2) | `wedge_reach` | shared-rim class | Zero (a seam is routed, Transverse refuses) |
| `boolean::ops::describe_edges` | `wedge_reach` | seam class | every sign |
| `boolean::reduce::sheets_part` (2) | `wedge_reach` | `bool_touch_sheets_part` | Zero (ends `== Sign::Negative`, so Zero is returned as "not parted" and acted on) |
| `boolean::slit::walls_inside` | `wedge_reach` | `bool_rider_wall_side` | every sign |
| `chord_join::chord_spec` | `wedge_reach` | MC `must_carry_description` | Zero, unsure: the second-order rung serves a determinate bend and an under-determined one alike, which may make it every sign |
| `edge_wedge::edge_wedge` | `edge_wedge_reach` | WV | every sign |
| `edge_wedge::edge_wedge_read` | `edge_wedge_reach` | WV | every sign (its `splitting::finish` caller serves Smooth only, a Zero use) |
| `euler::certify_edge_spec`, `certify_rebased_run` | `wedge_reach` | CERT | definite sign |
| `offset_axial::offset_charts_together_staged` (2) | `wedge_reach` | MC re-ask | every sign |
| `offset_together::offset_planes_together_staged` (2) | `wedge_reach` | MC re-ask | every sign |
| `pcurves::decision::walk_halves`, `walk_runs` | `stored_reach` | JT | every sign (turn) and definite (sheet) |
| `pcurves::lift::decided` | `stored_reach` | JT | every sign and definite |
| `pcurves::site::split_cache` (4) | `WedgeReach::reach`, `stored_reach` | JT | every sign and definite |
| `pcurves::site::site_rows` | `edge_reach` | JT | every sign and definite |
| `pcurves::site::turn_element` | `stored_reach` | JT | every sign and definite |
| `pcurves::tier3::pcurve_pass` (2) | `stored_reach` | JT | every sign and definite |
| `replace_face::plan_edge` (5) | `wedge_reach` | MC re-ask | every sign |
| `replace_face::plan_reanchors` | `wedge_reach` | MC re-ask | every sign |
| `split::split_edge_onto` | `wedge_reach` | MC `must_carry_description` | Zero, unsure, as `chord_spec` |
| `splitting::finish::describe_section_boundary` | `wedge_reach` | seam class, then WV | every sign |
| `splitting::rules::edge_wedge` | `edge_wedge_reach` | `dihedral_wedge`, then material side | every sign |
| `validate::tier3_local_checks_marked` | `WedgeReach::reach` | CERT, then WV | definite, then every sign |

About 41 call sites, counted as the reading pass counted them:
- every sign: about 18;
- definite sign: 5 (the certifications at `attach` ×2, `combine`, `euler` ×2);
- Zero: `route_rim` (2 calls), `stands_on`, `sheets_part` (2 calls), and `chord_spec` and `split_edge_onto` (both unsure);
- both a definite and an every-sign decision on one lever: about 13;
- none unclassified.

Only the definite-sign sites, the certifications, are served by the bound from below that every site reads today. `stands_on` and `sheets_part` look definite but return a Zero as a quiet `false` that their callers act on: a short lever turns a true Negative into "not opposed" or "not parted". They are Zero sites and need the bound from above with the others. The every-sign and mixed sites need both.

One composite consumer outside these two doors waits on this row too: `geom_brep::plane_torus_section`, called by `offset_axial`'s rim reader. It makes several decisions off one lever (the fork `pt_axis_in_plane` and the ovals' lean). It takes the axial frame's region from above about the torus's centre, and its both-bounds read is this row's design.

The shape these doors need exists once already: `offset_axial::ScopeRegion`, private to that module, holds a scope's points (read from below) and its faces' covers' hull (read from above), and gives `LeverBounds` from a pivot (`reach_from`). Look there before writing a second.

The classification was made by a reading pass, spot-checked at `stands_on` and `split_edge_onto`. Check each against the code when converting it.


## Ev's answer (2026-11-24, PR 7619)

"nice, this sounds like a real improvement!" (a comment by `evgunter` on the PR, 00:09Z). Approved as proposed: (A) a lever read off a consumed extent is known from both sides, a definite sign served at the bound from below and a Zero at the bound from above, a disagreement refused in band; (B) a definite sign of a datum that turns about a known line is levered from that line, a dihedral along a line edge from the edge's line; (C) curved edges and the joint turn are named as open. The text is on `oneround/ev-lever-two-sided` and merges with the code that makes it true; the fork is row 307 of `docs/DESIGN-FORK-LOG.md`.

**The build, in order.** Step 1 is this row's unit, `oneround/turn-lever` (PR 7262), re-scoped: every levered reading the turn-lever doors feed is decided against both bounds through one door, with a typed missing bound from above entered from what each of four mid-construction doors knows, covers read lazily, and no README change; no verdict moves at finite bounds at today's site. Step 2, on the `[ev]` PR's branch: the line site with the curve read (they land together), and the text. Step 3: curved edges and the joint turn, once their exact levers exist.

## Closed

Step 1 landed with PR 7262 (`oneround/turn-lever`, head `f367c609d5`, main `3125ddf637` merged in): every levered reading the turn-lever doors feed is decided against both bounds through one door whose answer type is what its caller acts on (`Acts`, sealed: `EverySign` answers `Decided`, `ZeroAsPositive` a bool), with a typed missing bound from above, covers read lazily, and the plane cover's hold charged its rounding in `running`. Reviewed by a concurrent pair (both approve with fixes, no MAJOR), two fix passes (T1 to T19, V1 to V7), the pair's delta read and one reviewer's confirming read of the second pass and of the merged head (APPROVE).

Hosted run 47458782017 on the head: every job green but `test (kernel)`, red on four names that are main's, each seen red on a clean build of main `1c22b9c7ec` by the lane or already on a row: `sweep` `a_flush_union_at_the_session_boxs_wall_holds` at 1e-12 and `topo` `euler` `a_fan_mev_rebases_the_plane_x_nurbs_class…` (GREEN rows filed in this PR), `offer_rows::every_offered_tolerance_passes_just_below_it` (`work/green/main-red-offer-rows-neighbours-lifted-in-band-quotes-a-positive-margin`), and the square-wall fuzzer (`work/germ/the-square-wall-fuzzer-finds-a-strip-crossing-at-a-tubes-top-read-tangent.md`). No experiment row: the unit was dispatched under the model comparison, concluded 2026-12-04.

What it leaves, each on a row: step 2 of PR 7619's build (the line site with the curve read, and the README text on `oneround/ev-lever-two-sided`) and step 3 (curved edges, the joint turn); `two-both-bounds-doors-and-two-edge-reaches-are-in-flight-on-two-units`; `two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face`; V2's charge as debt on `site-rounding-charges-owed-a-re-posing` (a vertex is held at the band plus about 1.8e-15 · (|p| + far)); `an-eight-fillet-blocks-validate-costs-a-quarter-more-for-cover-reads-its-wedges-never-ask`.

2026-12-07: `boolean::join::stands_on` and its decision `bool_rim_face_opposed` are deleted (SPLICE, `splice/sense-free-coplanar-overlap`), so the table's row for it and its two mentions below are history; the Zero sites are `route_rim`, `sheets_part`, `chord_spec` and `split_edge_onto`.

