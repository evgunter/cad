---
id: an-unread-edge-is-left-unmarked-not-refused-at-rest
kind: issue
title: An edge no means reads is left unmarked, not refused at rest
status: parked
opened: 2026-12-20
priority: P1
cost: H
blocked_on: [the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex, the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest, a-lunes-wall-refuses-at-its-tips-at-interval-where-its-pose-rounds, a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner]
---

Ev's answer to PR 9374's question 2: an edge the whole-edge contact
reader cannot read is refused at rest, typed as a kernel limit
(`SliverDihedral { check: Span }`), instead of being left unmarked. The
reader (PR 9514) merges without it. That answer still stands; only its
timing moves.

**What landing it breaks.** The rows under "Blocked on" below hold what
the refusal turns red, by cause. With the patch applied to PR 9707's
last head, `sweep`'s fast set, its pinned-corner and collapsed-side rows
and `self_intersection_proves_injectivity` go red in 27 tests at the
default ε; the other crates and the tour were last read with it before
that branch merged PR 9677. One demo was red, the skinned scene's
twisted loft.

**Done when** the reader reads these creases, the refusal lands with
C7's paragraph (taken out of PR 9374 at 30336892f3), and no demo
breaks, or at most two, each filed P0 (Ev's threshold on 9374).

**Landed in 9707.** The reader's readings landed without the refusal:
- creases at the enclosure scalars, their arms read off a chart's
  bracketed cells and its carrier's middle box;
- most pinned-corner and collapsed-side lofts: a sine exactly zero along
  a row touches where the faces' normals do not vanish along it, an
  end's exactly-zero lower orders are conceded on the same condition, a
  cell whose net lies exactly in one plane bends nowhere, and a cell
  that bounds no curvature is cut finer;
- the three `edge_contact` rows: crossings of two analytic faces along a
  spline carrier, read per knot span, and a chart's arc rows.

The refusal itself is kept as a patch,
`/root/.local/share/cad-work/unread-refusal/refusal-at-rest-v3.patch`
(the inverse of PR 9707's commit `f8b260f538`).

**Blocked on** these rows, each with tests red under the refusal in the
count of 2026-12-29 below:
- `a-lunes-wall-refuses-at-its-tips-at-interval-where-its-pose-rounds`
  (a posed collapsed side at `Interval`)
- `a-pinned-arcs-control-points-part-by-an-ulp-beside-its-corner`
- `the-contact-reader-has-no-arm-at-a-pinned-corner-that-is-an-apex`
- `the-slow-sets-elbows-and-full-turn-pinned-vertex-are-refused-at-rest`

Two blockers have gone, since their tests pass under the refusal at each ε:
`rational-lens-walls-crossings-are-unread-at-interval`, and PR 10036 (closed
unmerged; PR 10661 landed in its place), which stood for
`two-walls-rows-held-in-enclosures-read-no-one-net`.

**A false `Intersection` under it, 2026-12-22** (the audit of LEVER's spline tube check, on `oneround/ev-definite-sign` at `b0a400f7a6`; one lane's measurement, not yet reviewed). At certification, `certify.rs`'s `edge_contact` maps `WedgeRefusal::InBand` to `Ok(())`, so an analytic pair whose whole-edge reading is in band certifies on its seven interior samples, which C7 says never establish a class between them.
- **Witness** (`f64`, ε 1e-9, reach 1): the plane z = 0 and a unit cylinder whose axis leans γ off the plane; the ellipse built by `ellipse_anchored` at the near vertex, over ψ in (−1e-4, 1.5e-4). The faces' sine at the vertex is sin γ.
- γ = 1e-6: the reader decides a crossing, correctly.
- γ = 1e-10 and 1e-12: every interior sample is definite (least about 6e-6, levered), `pair_contact_class` answers in band (`contact_crossing`), and `EdgeCurve::certify` answers `Ok`: an `Intersection` whose sine is 1e-10 at an interior point.
- **Where it matters:** analytic pairs on a closed-form carrier have no other whole-span proof. The other lanes each run a tube or an exact row reading.
- **Not known yet:** whether a public door can mint this edge, and which selector the witness carries (a structural one owes no transversality margin). The lane is asked both.

## 2026-12-26: a plain wrapped loft is a witness

Found by the review of PR 11357, which lets a selection ask which way an
edge turns and refuses where the body keeps no class. A hexagon of radius
1 lofted to an octagon of radius 0.8 a metre up, `LoftMatch::Wrap`,
v-degree 1, at `f64` and the default ε, finishes with 28 edges, of which 2
keep no class. Both are seams between two spline walls. The other 12 seams
read convex, with the same role and the same kinds of face, so an author
who asks for this loft's sharp edges is refused and has no predicate that
parts the two from the rest. A circle wrapped to a square refuses too, and
so does a square to a polygon to a circle. All of
these are read since 2026-12-30 (the last section below), and the first is
held by `a_wrapped_lofts_seams_all_read_convex`
(`crates/editor-core/tests/an_edges_turn_is_its_angle_of_material.rs`).

## 2026-12-29: what the refusal breaks on today's main

Counted by SECTARMS in a scratch tree, not on any branch: `1f4e2c39457` (PR
11649's head, since merged) with `f8b260f538` reversed, and a print of why
the reader is silent. Every red was run again with the refusal switched off.
Nothing was built on it.

**One tour scene breaks, the duct adapter, at each ε.** That is under Ev's
threshold of two. The tour stops at its first refusal, so it was also walked
whole with unread edges printed and let stand: at 1e-9, 1e-6 and 1.37e-12 no
other scene has one. The certified cells have none and the wild demos have
none, each run at the default ε.

| Red in the tour's suite | Edge | Why the reader is silent |
|---|---|---|
| the scene, by 5 tests: the walk at three ε, `the_solid_adapter_does_not_shell`, `each_gallery_document_denotes_its_scene_or_says_why_not` | 8 seams between two spline walls on a spline carrier, tangent, of `LoftMatch::Wrap` at v-degree 1 | no crossing arm; 2 of 20 pieces are open, at depth 10 |
| `the_bulb_and_the_loft_join_at_the_tangent_rim`, a body in no scene | cylinder and spline wall on a circle | the turn bound's caps, `wedge_span_halvings` (6) and `wedge_span_stations` (64) |

Both bodies are right on main: the adapter's volume meets a closed form that
reads nothing of the loft, and the join's volume and mesh meet its operands'.
`a_plate_off_centre_and_a_tight_gap_are_caught` is red without the refusal
too (`main-red-the-bearing-plates-violated-gap-runs-out-of-cell-pairs`).

**The fast sets** of `geom-brep`, `topo`, `sweep`, `mesh` and `editor-core`,
20,550 tests: 14 red by the refusal at 1e-9, 16 at 1e-6, 15 at 1.37e-12. **The
slow rows** that the blockers name, 25 tests: 13, 14 and 13, four of them
red in the fast sets as well. One red more in each fast set is the refusal's own
table (`a_finding_stands_as_its_ending_reads`), to be written with it. The
fast sets of other crates, and slow rows no blocker names, were not run.

Sound bodies that would stop building, by the row that holds them. *Cap*: a
named cap ended the reading. *No arm*: no work would have read it.

| Row | Tests | Edge | Why |
|---|---|---|---|
| the apex | `a_corner_pinned_through_three_sections_builds`, mesh's `a_collapsed_side_walls_samples_stay_under_their_certificates` | spline wall and spline wall or plane, on a line | cap: `DEPTH`, one piece open |
| the apex | `a_corner_pinned_through_a_cubic_solve_stays_one_point`, `an_edge_with_no_class_refuses` (editor-core) | spline wall and plane, on a line | no arm |
| the ulp | `a_sweep_turning_about_a_profile_edge_builds_its_wedge` | spline wall and plane on a line; two spline walls on a spline | no arm |
| the ulp | `a_pinned_sub_arc_joint_builds_as_a_pinned_corner`, `a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one` | spline wall and plane or spline wall, on a circle | the turn bound reads no number, no cap |
| the ulp | `a_full_turns_pinned_vertex_builds` | spline wall and plane, on a circle | cap: `wedge_span_halvings` |
| the collapsed end | `a_pinned_corners_wall_is_embedded_*` at `f64` and as built at `Interval`, `a_pinned_square_turned_6_0_is_embedded` | spline wall and plane or spline wall, on a line | cap: `DEPTH`, one piece open |
| the collapsed end | `a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_interval` | spline wall and plane, on a line | no arm |
| the collapsed end | `a_half_disc_turned_in_the_last_slab_builds_a_lune_on_a_straight_slab` | two spline walls, on a circle | cap: `wedge_span_halvings` |
| the elbows | `a_circle_elbows_pinched_wall_is_embedded`, `a_tilted_circle_elbow_just_clear_of_its_tangent_builds`, and at 1e-6 alone `an_elbow_reads_alike_from_every_spelling` | spline wall and plane, on a circle | cap: `wedge_span_halvings`; at 1e-6 and 1.37e-12 the turn bound reads no number for the first two |

The causes are read at 1e-9 unless another ε is named. A test that stops at its
first refusal, as the elbows' do, gives the cause of that one body. Where `DEPTH` ends the
reading, the piece left open is the one at an end, so more halvings are not
expected to settle it (not tried).

Reds on ground that no blocker holds:

| Test | Edge | Why | Body |
|---|---|---|---|
| `a_turn_that_is_not_told_stays_whole_within_the_band_alone` (sweep) | two spline walls, on a spline | cap: `DEPTH` | right to within the band, which the row is about |
| `a_fold_within_a_band_of_a_struts_end_is_its_vertexs` (sweep) | spline walls and planes, on splines and lines | every piece stuck at depth 8, no cap | the same |
| `the_walls_beside_a_strut_hold_one_column` (sweep, 1.37e-12 and 1e-6) | two approximated walls, on a spline | the touch is in band at the first cut | right |
| `a_walls_rim_on_another_faces_plane_at_the_seam_is_told` (topo) | two spline walls at a chart's seam, tangent | no method reads a tangency there | **wrong**: it meets itself |
| `a_folded_face_reads_its_loop_and_is_refused_as_meeting_itself` (topo) | spline wall and plane, on a line | no arm | **wrong**: its face folds over itself |
| `a_loft_whose_wall_folds_over_its_cap_is_refused`, two `a_cup_*` rows (topo) | spline wall and spline wall or plane | no arm; a cup's wrap edge has no method | refused already; one finding more |
| `an_edge_within_the_tolerance_certifies_at_any_aspect`, `an_edge_ends_at_a_crossing_only_within_eps_of_it` (1e-6 alone) (geom-brep), `the_lever_is_picked_at_the_sample_and_the_drift_read_past_it` (topo) | analytic pairs, at `edge_contact` | touch in band; the turn bound reads no number; cap: `DEPTH` | no body |

So the refusal costs one scene, and every loft in the first table: corners
pinned through several sections, partial and full turns about a pinned
vertex, and circle elbows near their tangent.

## 2026-12-30: walls that come to a point are read

A wall's direction across its row is now read with the factor that vanishes
at a point end divided out (`PosedRow::ways`,
`crates/geom-brep/src/contact.rs`). That takes the adapter, the half disc's
lune and the collapsed-end rows at `f64` out of the tables above, and
`a_pinned_corners_wall_is_embedded_at_interval_as_built_and_far_out`.

Bodies that build, and how many of them hold an unread edge, at 1e-9. The
wraps are between regular polygons of 3, 4, 5, 6, 8 and 12 sides and circles
of two and four arcs. The pinned lofts tilt one such outline about a point on
it, by 10 to 150 degrees, both ways.

| Loft | before | now |
|---|---|---|
| wrap, v-degree 1 (288) | 288, of which 214 | 288, none |
| polygon pinned, v-degree 1 (120) | 120, of which 84 | 120, none |
| polygon pinned, v-degree 2 (120) | 120, all | 120, all |
| circle pinned, v-degree 1 and 2 (40) | 27, all | 27, all |

At 1e-6 and 1.37e-12 the wraps and the pinned polygons count alike, and the
same bodies build before and now at each ε. No edge's
mark went from one side to the other at any ε. So what the refusal still
costs is a corner pinned through three sections and an arc's rim at a pinned
corner, and no wrap.

**The count of 2026-12-29 was short.** Four more slow rows of `sweep` are red
under the refusal, and it named them nowhere:
`a_lunes_wall_is_embedded_at_interval_as_built_and_far_out`,
`a_lunes_wall_is_embedded_at_its_collapsed_sides_at_interval`,
`a_pinched_elbow_is_embedded_however_its_rims_are_cut` and
`a_pinched_elbow_with_a_seam_in_two_edges_is_embedded`. Slow rows that nobody
named were not run, so the count is a lower bound.
