---
id: m6-sense-gate-recorded-residuals
kind: issue
title: M6-6 sense-gate residuals — the recorded classes outside the gate, with their flip conditions
status: closed
opened: 2026-08-07
refs: [223, 250]
priority: P1
cost: C
closed: 2026-12-09
---

## From GitHub issue 226

Opened 2026-08-07; 0 comments.

Tracking issue for #223's recorded residuals (Ev's ask — recorded AND scheduled). Each is pinned in-tree (the pin's doc names its flip condition; the pin fails the day the condition lands, forcing the honest update):

1. **Conic-trimmed cylinder walls slip both gates** (residual 4, the review's executed counterexample): cut_cylinder's ellipse-trimmed wall — single-wall flip green, whole-body inversion green with positive volume, export-flip-reimport green. Pin: `cut_cylinder_conic_trim_residual_stays_green`. **Flip condition: the ellipse-rim material-side encoding** (extend boundary_material_sign's rim vocabulary past circles). Sequencing: a rider on whichever unit next touches the rim-classification family, or its own S unit if the M6 exit walk wants it sooner.
2. **Rimless-band half-flip invisible** (V=0 Zero-exempt; the ball's single-encoding limit). Pinned as residual at #223. Flip condition: a shell-level orientation check or a second encoding channel — genuinely open design, sized with the next props unit.
3. **NURBS faces bit-free** (winding-derived quadrature — outside the four-kind scope by the ratified unit shape). Flip condition: a NURBS material-side encoding, naturally riding the NURBS-vocabulary growth (stage-1 recognition era).
4. **Arc-bounded planar caps check-6-exempt** (the pre-existing deferral; whole-body cases now caught via circle-rimmed curved walls — but a body with ONLY arc-bounded planar faces + conic-trimmed walls remains uncovered, per residual 1's counterexample). Flip condition: check 6's arc-bounded planar arm. **NEW FACT (VERBS-1031B, 2026-09-03): the class now has a PRODUCER, and that turns this residual from a coverage hole into an assigner/checker divergence.** `merge_faces::loop_winding` learned the arc-bounded winding arm, so `merge_coplanar_faces` now MINTS merged planar faces whose outer loop and rings ride circles (four per teapot cup) and ASSIGNS their outer/ring roles from the `bool_ring_run_winding` predicate — while check 6, the same predicate's third site, still skips exactly those loops. Roles are therefore assigned by a functional the validator cannot check. Measured rather than argued: under VERBS-1031B's MUT-2 (the bulge correction applied backwards) the cup's merge SUCCEEDS with every annulus inside out and `validate_geometric` stays `Ok(())`. The flip condition is unchanged and is now owned, with its refusal-surface cost, by `verbs-1031b-assigner-checker-divergence` (JOIN, closed at JOIN's opening on what main carried) (adopted by CURVED 2026-09-04; its plan carries the lane). **2026-09-24 (ATREST-4): the circle half is now checked.** Check 6's planar arm examines loops of `Line` and `Circle` carriers through the same winding the merge's role assigner decides on (`crates/topo/src/loop_winding.rs`), so an inverted arc-bounded planar face refuses `LoopRoleInverted`. Sharing the functional means the check falsifies a role or bit a producer STORED wrongly, not an error in the functional itself (VERBS-1031B's MUT-2 would move both sides together); the functional's arc term is pinned independently by an extruded washer whose roles come from `profile`'s containment pass (`an_inverted_cap_refuses_at_its_arc_ring_as_well_as_its_outline`). What remains of this residual is a planar loop riding an `Ellipse`, spiric or NURBS carrier: `work/restfront/check-6-planar-arm-skips-ellipse-and-nurbs-loops.md`. **2026-09-25 (ATREST-13): the ellipse half is now checked** — check 6 answers every loop the shared winding answers, so `cut_cylinder`'s whole-body inversion refuses at both planar faces (the pin, residual 1's, is now `cut_cylinder_conic_trim_wall_flip_is_caught_and_the_inversion_refuses_at_both_planes`). What remains is a planar loop riding a spiric or NURBS carrier, on the same row.

These are walk material for M6's exit (carried items with named owners per the walk discipline); none blocks the walk itself.

## Re-read (PROPS orchestrator, 2026-09-05 — a read-only census at `fa31d6187`)

This item is a TRACKER, not a unit. What the census found, per residual:

1. **Conic-trimmed walls**: the pin was re-cut as
   `cut_cylinder_conic_trim_wall_flip_is_caught_and_the_inversion_is_the_residue`
   (`crates/step-export/tests/m6_6_sense_gate.rs:365`): each single-wall
   flip now refuses with `LaminaWedge` (the material-wedge arm, one
   dimension down); what remains is the WHOLE-BODY inversion staying green
   with positive volume. The flip condition is unchanged — an ellipse-rim
   material-side encoding — and the obstacle is the premise, not the
   vocabulary: a tilted section is not an iso-`v` rim, so
   `props_rim_level` itself has to be restated for it
   (`geom-brep/src/props/curved.rs:1173-1201`). PROPS ground after the
   inheritance; a D→H unit of its own when the sphere/quad lanes are done.
2. **Rimless-band half-flip**: `ball_half_flip_is_caught_at_the_shared_edge`
   (`m6_6_sense_gate.rs:250`) — the half-flip refuses `LaminaWedge` at the
   bands' shared edges; the face-level `Unencoded` exemption
   (`curved.rs:196-197`, `validate.rs:4004`) is untouched by design, and
   the fully inverted ball is caught by `NegativeVolume` only. The
   "shell-level orientation check" is partly what the edge-local wedge
   arm now is; the pair-level question is a design conversation, not a
   patch.
3. **NURBS faces bit-free**: the change detector
   `loft_concave_arc_walls_face_out_and_a_flip_is_invisible_below`
   (`crates/sweep/tests/m5_s11_concave_sense.rs:644`) fires the day the
   `spline_chart().is_some()` skip (`validate.rs:3985`) is removed. Rides
   the NURBS vocabulary; not schedulable here.
4. **Arc-bounded planar caps**: CURVED's lane (`work/curved/plan.md`),
   on TOPO's territory (`validate.rs` and `merge_faces.rs` are
   `work/topo/program.md`'s literal paths; no open PR touches either
   today). Not PROPS'.

Doc drift fixed here: the divergence item's path (it lives under
`work/curved/`); `validate.rs:3826` cites a `work/verbs/` path that does
not exist — TOPO's line to fix. Residual 1's pin name above is the old
one.

## Residual 2, extended: what the MEASURING door answers (SENSE-DOORS, 2026-09-15)

Both of SENSE-DOORS' reviewers exercised the one-band-reversed ball
through the public API and found the same two things, which the residual
above records only half of. On a revolved unit ball with ONE band's
`Face::sense` flipped (`Body::set_face_sense`):

1. **`topo::props::mass_properties` answers volume exactly `0.0`, with
   no error.** The two hemispheres' radial terms cancel term for term,
   so the door a user reaches for first returns a plausible-looking
   number for a body that encloses nothing. The residual above is
   written about what the GATE sees; this is what the MEASUREMENT says,
   and a caller who never runs tier 3 gets it silently.
2. **Tier 3 refuses, and the refusal names the wrong thing.**
   `validate_geometric` raises exactly one `LaminaWedge { edge }` — the
   seam meridians reading as conformal contact — on a body whose defect
   is an inverted face, and it reports one edge although both seam
   meridians are lamina. There is no `CurvedSenseInverted`: the lamina
   reading wins first. That is MATE3's known `LaminaWedge`-message
   problem on the exact shape this residual is about.

Pinned as of SENSE-DOORS (PR 2649):
`crates/mesh/tests/r2_sense_e2e.rs::a_reversed_band_measures_zero_and_is_caught_only_by_tier_three`
asserts all three of the ball's volumes and both refusals, so the day
either half changes the row says so. Flip condition for the residual is
unchanged (a shell-level orientation check or a second encoding
channel); what is added here is that the measuring door's silence is
part of what that design conversation has to answer.

**Half 1 closed (FLUX, 2026-10-21).** The measuring door now reads the
ball's seam region as tier 3 does (`crates/topo/src/props.rs`,
`seam_refusals`), and refuses the one-band twin
`PropsError::SeamRegionSensesDisagree`, the lamina tier 3 names. The row
is now
`crates/mesh/tests/r2_sense_e2e.rs::a_reversed_band_is_refused_as_a_lamina_by_both_doors`.
Half 2, tier 3 naming a lamina rather than the inverted face, stands.

## Residual 2's misnomer, a second instance: a rod with one wall reversed (SENSE-FOLD, 2026-09-15)

A rod (two half-arc profile segments extruded: two half-cylinder walls
on one chart, two planar caps) with ONE wall's `Face::sense` flipped
raises three errors for the one defect through `validate_geometric`:
check 4 names the wall (`CurvedSenseInverted { face }`, the bit read
directly), and the material-wedge arm raises `LaminaWedge { edge }`
on each of the two SEAMS the reversed wall shares with its honest
twin — the same cylinder, osculating jets, opposed material sides,
read as conformal contact. Unlike the ball's case the bit IS named
here, so the misnomer is a duplicate rather than a substitute; but a
user still reads two edges as broken for a face that is. Pinned as
`crates/sweep/tests/r2_sense_fold_probes.rs::a_reversed_rod_wall_is_named_by_check_4_and_read_as_lamina_at_both_seams`
(exact error set: the wall once, the two seams, nothing else), so
the day the wedge arm stops reading a reversed wall as lamina the row
says so.

## Residuals 3 and 4 have a CONJUNCTION, and it is a whole body (ATREST-2, 2026-09-20)

Measured, not argued. `sweep::loft_body` over a bulged profile — the
`arc_section` three-station loft — carries residual 4 on its caps
(arc-bounded planar faces, `all_lines`-gated out of check 6's planar
arm) and residual 3 on all four of its walls (spline charts, skipped
by name by the curved arm) at the same time. **Every** `Face::sense`
in the body is therefore unread by the at-rest battery, so inverting
all six bits at once leaves `validate_geometric` `Ok(())` with the
metered enclosure bit-identical and positive.

It is **not** the first whole-body inversion recorded here to stay
green — residual 1's `cut_cylinder` is one already. What is new is
which residuals do it and how cheaply: residuals 3 and 4 in
conjunction, over the whole face population rather than part of it,
with no conic-trimmed wall needed (residual 1's counterexample shape)
— an ordinary loft over an ordinary bulged sketch suffices. The
line-bounded control prism, same constructor, refuses exactly two
`LoopRoleInverted` — one per cap, none from its four walls. The
2x2 over {bulged, unbulged} x {3 stations at v-degree 2, 2 stations at
v-degree 1} isolates the discriminant: the outcome is constant along
each carrier row, so station count and degree move nothing and the
`Circle` carrier on the cap loop is the whole difference.

Two further facts for the file. The inversion is reachable through the
PUBLIC `topo::Body::set_face_sense`, not only through
`flipped_face_sense_for_tests`, so this is a gap rather than a
test-door artefact. And a fifth gate belongs in the residual list
beside the four already there: tier 3's check 4 MATERIAL arm (the
`validate` banner's "Tier 3, checks 4-5" sweep; `C7` is the tangency
VOCABULARY the arm consults, not a tier) reads
`Face::sense` on both sides of a definitely-smooth edge, but
`nurbs_adjacent` short-circuits before it, so on a body every edge of
which touches a spline chart — every loft — that reader is unreachable
too. Deliberate and documented (no derived contact class exists on a
spline chart), recorded here so the enumeration is complete.

Pinned in `crates/sweep/tests/m5_s10_face_sense.rs`:
`only_the_line_bounded_cap_refuses_a_whole_body_sense_inversion`,
`every_sense_reading_gate_shuts_on_the_arc_loft`,
`the_public_sense_door_builds_an_inverted_arc_loft_tier_3_accepts`.
Write-up:
`work/atrest/sense-inversion-is-invisible-to-tier-3-on-arc-capped-lofts.md`.
The import-side consequence is
`work/importgate/step-import-adopts-an-inverted-same-sense-outside-the-cylinder-cone-guard.md`.

## Home

`work/issues/`: the four residuals span `validate` check 6, the props sense gate and the NURBS vocabulary, and no open program's charter claims the set — VERBS cites only residual 1, as VERBS-CONE's known trap.

## Residual 3, extended: a ∖ void's spline walls flipped back finish at rest (SPLICE PR 6476 review, 2026-11-03)

Now that ∖ and ∩ admit spline faces (PR 6476), a reversal that ignored
`sense` on spline faces would build a wrong body that nothing catches.
The reproducer comes from PR 6476's first reviewer:

- `brick ∖ prism`, with the brick `[−3, 3]² × [−1, 3]` around
  `sweep::test_support::loft_prism`, builds a cavity whose four NURBS
  walls are `sense = false`.
- Flip each wall back (`Body::flipped_face_sense_for_tests`). That is
  the body a reversal ignoring `sense` on NURBS faces would build.
- `AtRestBody::validate` admits it.
- `mass_properties` reads the same `135 m³` for it.

The planar caps the walls meet keep the reverted sense, so the walls'
material sides disagree with their neighbours at every wall–cap edge,
and still no check refuses. This is residual 3's `spline_chart()` skip,
exercised for the first time on a body a public op returns.

Pinned as found:
`crates/sweep/tests/spline_subtract_intersect_census.rs::finding_a_cavity_with_its_spline_walls_unreversed_passes_the_gate_at_the_true_volume`.
That row goes red the day the gate refuses it. Its companion
`a_subtracted_spline_void_carries_its_walls_reverted` holds that the
void door does flip them.

The gate's territory (`crates/topo/src/validate.rs`) is RESTGATE's
among its siblings (`work.py territory`), so the flip condition lands
there.

## Residual 3's reproducer is refused (2026-11-25, INSIDE `inside/ray-spline-face-arm`)

With point containment's ray test reading spline faces (the line ×
spline patch arm of `curve_face::cross`), the side-at-infinity reader
casts aimed rays at the cavity's NURBS walls and reads their sense, so
the flipped cavity's shell reads as a second outer shell and
`topo::finish` refuses it `SolidOuterShells { outer: 2 }`. The pinned
row is now `a_cavity_with_its_spline_walls_unreversed_is_refused_at_the_gate`.
Measured on this one reproducer only; residual 3's `spline_chart()`
skip in the gate itself (`validate.rs`) is not changed by this, so
whether another wrong-sense spline body still passes is open.

2026-12-20 (BOXFINISH, `boxfinish/spline-sense-gate`): the gate's skip
is gone. Check 6 reads a spline face's sense against the sign of its
loops' signed area in its chart, so the reproducer is refused face by
face (`CurvedSenseInverted` on each flipped wall) before any shell's
role is read, and every subset of its walls flipped is refused by
those walls
(`every_subset_of_the_cavitys_walls_flipped_is_refused_by_those_walls`).

## Closed (VERDICT triage, 2026-12-09)

A tracker, not a unit; each residual now has its own disposition.
1. Conic-trimmed cylinder walls — closed:
   `cut_cylinder_conic_trim_wall_flip_is_caught_and_the_inversion_refuses_at_both_planes`
   (`step-export/tests/m6_6_sense_gate.rs`), by check 6's planar arm and
   the rotational lane's signed chart area.
2. Rimless-band half-flip — the measuring half closed by FLUX; the
   naming half moved onto RESTFRONT's
   `same-surface-faces-sharing-an-edge-need-not-carry-one-sense-bit`.
3. NURBS faces bit-free — still open; filed as RESTFRONT's
   `a-spline-faces-material-side-is-read-by-no-sense-gate`, since claimed
   into `work/boxfinish/`.
4. Arc-bounded planar caps — closed for circles and ellipses; the rest
   is RESTFRONT's `check-6-planar-arm-skips-ellipse-and-nurbs-loops`.
