---
id: symbolic-tier-census
kind: issue
title: the symbolic tier's census: every identity-shaped predicate name, bucketed, with its evidence
status: closed
opened: 2026-09-04
closed: 2026-12-24
priority: P3
cost: D
---

**The long form of M10-7's census** — the full table, one row per name,
which `geom_core::sym`'s module docs summarize and cite. It lives here
rather than in the module because 104 rows of evidence is a reference
and the module needs to stay readable; the module carries the counts,
the argument and the two families that matter, and points here for the
rest.

## The sweep, stated so it can be re-run

Two greps over `crates/` and `demos/`, then a filter:

```
A: grep -rhoE '(decide|decide_bounds|classify)\(\s*"[a-z0-9_]+"' --include=*.rs
B: grep -rhoE '"[a-z0-9_]*(coincid|cosurface|identity|endpoint|on_surface|
                on_locus|on_carrier|_gap|carrier|parallel|matches|circles)
                [a-z0-9_]*"' --include=*.rs
```

then the union, minus the bare filter words themselves (`carrier`,
`parallel`, `matches`, `identity`, `circles`, `coincide`, `coincident`,
`coincidence`, `no_carrier`) and minus test-harness names matching
`matches_loopbuilder`. **106 names** at M10-7; **104 rows** since
`bool_germ_frame_axes_parallel` retired into the section table's
`cc_axes_parallel` (TANG, PR 4118) and `plane_nurbs_on_locus` into
both `ssi_on_locus` and `ssi_on_locus_foot`: it decided the larger of
the plane residual and the wall foot, which the plane × NURBS lane now
decides under those two names.

**Its blind spots, which are the previous sweep's and are still real.**
A misses a predicate named through a wrapper or a table — and that miss
is not hypothetical here: `carrier_endpoint_start`, the name M10-3's
whole finding turned on, does not appear in A, because its site reaches
the funnel through a crate-local helper. B cannot tell a predicate name
from any other string literal of that shape, which is why the
`pncad-py` tag strings arrive and have to be bucketed out by hand.
Neither sees a name using none of the filtered words — see *Outside the
filter* below, which is the class that costs.

**106, not the 66 the previous sweep reported.** The earlier number is
not reproducible from a rule written down anywhere, so this file states
its own rule rather than quoting a count it cannot re-derive. The
difference is filter width, not new predicates: the buckets' SHAPE is
unchanged, and the one claim that matters — that the IMPLICIT bucket is
exactly S-CERT's quantities and no more — holds at either width.

## The counts

| bucket | count |
| --- | --- |
| IMPLICIT (S-CERT's frontier) | 3 |
| NOT A PREDICATE | 8 |
| EXPLICIT | 93 |
| **total** | **104** |

**The table is M10-7's sweep less its retirements, not a re-run.**
Re-running the rule above on 2026-10-06 (PR 4118) returns 482 names:
the kernel has named many predicates since M10-7, and the table has
not followed. Four table names no longer appear in the sweep at all:
`arc_continue_needs_arc_carrier`, `arc_continue_off_carrier`,
`path_arc_continue_on_carrier`, and the retired
`bool_germ_frame_axes_parallel` (removed).

`EXPLICIT` means the margin is a closed form in the parameters over
analytic carriers — a distance, a dot, a cross, a radius difference, a
levered sine — which is what the normal form is made of. Nine of them
carry a MEASURED symbolic/numeric split from
`editor-core/tests/m10_7_census_probe.rs`; the rest carry their site,
and the site is the evidence: a closed form is visible in the
expression the predicate is handed. Many sit on paths that run at `f64`
over no parameter box at all (the `mate`/`coset` family, the boolean
contact verifier), so no fixture in this repository can exercise them
symbolically — that is a statement about the fixtures, not about the
margins.

## Outside the filter, and this is the class that costs

**Five names the sweep's word list cannot see, which the driver's own K
CSV shows deciding or bounding a ceiling.** None contains any filtered
word, so no sweep of this shape would ever have listed them — and two
of them are what bounds the slab today.

| name | why it is not in the sweep | what it does |
| --- | --- | --- |
| `newell_plane_residual` | no filter word | 1,584 symbolic decisions in the driver population; and its INVALID arm is what a one-leaf replay of a wide box fails on |
| `segment_straightness` | no filter word | 1,650 symbolic decisions |
| `witness_at_mid_parameter` | no filter word | 1,377 symbolic decisions |
| `dihedral_wedge` | no filter word | the predicate that SETS the slab's ceiling, by landing in the band |
| `arc_diameter_clearance` | no filter word | `[-3e-4, 1.7e-3]` on a 0.73 mm margin at a ±0.5 mm box (R1's bracket) — dependency widening on a clearance three decades from zero |

**What this says about the census as an instrument.** It was built to
answer "which identity-shaped predicates does the tier reach", and it
answers that. It does not answer "which predicates bound certification",
and the two questions have different populations: the ceiling is set by
a predicate the census cannot name. The follow-on is
`work/sym/real-margin-dependency-widening.md`, whose population is the K
CSV rather than a name filter.

## The table

| name | bucket | evidence | site | rule (M10-8) |
| --- | --- | --- | --- | --- |
| `offset_corner_on_surface` | IMPLICIT | an offset corner found by a root solve on a moved surface | `crates/topo/src/offset_derive.rs` | not in the M10-8 documents |
| `ssi_on_locus` | IMPLICIT | a marched intersection point's residual | `crates/geom-brep/src/ssi/certify.rs` | not in the M10-8 documents |
| `ssi_on_locus_foot` | IMPLICIT | the foot of that point's projection | `crates/geom-brep/src/ssi/certify.rs` | not in the M10-8 documents |
| `arc_continue_needs_arc_carrier` | NOT A PREDICATE | a `pncad-py` tag string, never a classified margin | `crates/pncad-py/src/tests.rs` | not in the M10-8 documents |
| `arc_continue_off_carrier` | NOT A PREDICATE | a `pncad-py` tag string, never a classified margin | `crates/pncad-py/src/tests.rs` | not in the M10-8 documents |
| `carrier_in_chain` | NOT A PREDICATE | a `pncad-py` tag string, never a classified margin | `crates/pncad-py/src/tests.rs` | not in the M10-8 documents |
| `carrier_kind` | NOT A PREDICATE | a diagnostic name on an `Indeterminate` carrying `MarginDiag::Invalid` | `crates/topo/src/boolean/carrier_eq.rs` | not in the M10-8 documents |
| `encloses_leg_carrier` | NOT A PREDICATE | a `pncad-py` tag string, never a classified margin | `crates/pncad-py/src/tests.rs` | not in the M10-8 documents |
| `frame_coincidence` | NOT A PREDICATE | a `pncad-py` tag string, never a classified margin | `crates/pncad-py/src/py/mate.rs` | not in the M10-8 documents |
| `measure_not_parallel` | NOT A PREDICATE | a `pncad-py` tag string, never a classified margin | `crates/pncad-py/src/tests.rs` | not in the M10-8 documents |
| `rebind_identity` | NOT A PREDICATE | a `pncad-py` tag string, never a classified margin | `crates/pncad-py/src/tests.rs` | not in the M10-8 documents |
| `arc_apex_identity` | EXPLICIT | closed form at the site | `crates/profile/src/seg.rs` | — |
| `bool_curved_contain_carrier` | EXPLICIT | closed form at the site | `crates/topo/src/contain.rs` | not in the M10-8 documents |
| `bool_dir_parallel` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/sectors.rs` | not in the M10-8 documents |
| `bool_face_disc_carrier` | EXPLICIT | closed form at the site | `crates/topo/src/contain.rs` | not in the M10-8 documents |
| `bool_faces_parallel` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/sectors.rs` | not in the M10-8 documents |
| `bool_plane_parallel` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/contact_verify.rs` | not in the M10-8 documents |
| `bool_sphere_escape_parallel` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/ops.rs` | not in the M10-8 documents |
| `bool_sphere_extent_gap` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/ops.rs` | not in the M10-8 documents |
| `bool_sphere_sphere_gap` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/ops.rs` | not in the M10-8 documents |
| `carrier_circles_external` | EXPLICIT | closed form at the site | `crates/profile/src/seg.rs` | not in the M10-8 documents |
| `carrier_circles_identity` | EXPLICIT | MEASURED 6 / 0 (symbolic / numeric) | `crates/profile/src/seg.rs` | plain |
| `carrier_circles_internal` | EXPLICIT | closed form at the site | `crates/profile/src/seg.rs` | not in the M10-8 documents |
| `carrier_cyl_axis_offset` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/contact_verify.rs` | not in the M10-8 documents |
| `carrier_cyl_axis_parallel` | EXPLICIT | MEASURED 3 / 0 (symbolic / numeric) | `crates/topo/src/boolean/contact_verify.rs` | plain |
| `carrier_cyl_radius` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/contact_verify.rs` | not in the M10-8 documents |
| `carrier_endpoint_end` | EXPLICIT | MEASURED 56 / 16 (symbolic / numeric) | `crates/geom-brep/src/certify.rs` | plain |
| `carrier_endpoint_start` | EXPLICIT | MEASURED 56 / 16 (symbolic / numeric) | `crates/geom-brep/src/certify.rs` | plain |
| `carrier_in_seam_halfplane` | EXPLICIT | closed form at the site | `crates/geom-brep/src/certify.rs` | not in the M10-8 documents |
| `carrier_line_circle` | EXPLICIT | closed form at the site | `crates/profile/src/seg.rs` | — |
| `carrier_matches_mapped_source` | EXPLICIT | MEASURED 288 / 72 (symbolic / numeric) | `crates/sweep/tests/m5_s12_curved_ops_interval.rs` | plain; D + the door (M10-10) |
| `carrier_on_seam_side` | EXPLICIT | closed form at the site | `crates/geom-brep/src/certify.rs` | not in the M10-8 documents |
| `carrier_on_surface_1` | EXPLICIT | MEASURED 216 / 72 (symbolic / numeric) | `crates/geom-brep/src/certify.rs` | plain+A0, A0 |
| `carrier_on_surface_2` | EXPLICIT | MEASURED 216 / 72 (symbolic / numeric) | `crates/geom-brep/src/certify.rs` | plain, A0; D + early A/B (M10-10) |
| `carrier_sphere_center` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/contact_verify.rs` | not in the M10-8 documents |
| `carrier_sphere_radius` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/contact_verify.rs` | not in the M10-8 documents |
| `carrier_torus_axis_parallel` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/carrier_eq.rs` | not in the M10-8 documents |
| `carrier_torus_center` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/carrier_eq.rs` | not in the M10-8 documents |
| `carrier_torus_major_radius` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/carrier_eq.rs` | not in the M10-8 documents |
| `carrier_torus_minor_radius` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/carrier_eq.rs` | not in the M10-8 documents |
| `cc_axes_parallel` | EXPLICIT | closed form at the site | `crates/geom-brep/src/intersect.rs` | not in the M10-8 documents |
| `cc_parallel_gap` | EXPLICIT | closed form at the site | `crates/geom-brep/src/intersect.rs` | not in the M10-8 documents |
| `census_backstop_gap` | EXPLICIT | closed form at the site | `crates/topo/src/census.rs` | not in the M10-8 documents |
| `chart_region_carrier_tilt` | EXPLICIT | closed form at the site | `crates/topo/src/chart_region.rs` | not in the M10-8 documents |
| `chart_region_parallel` | EXPLICIT | closed form at the site | `crates/topo/src/chart_region.rs` | not in the M10-8 documents |
| `compose_seam_gap` | EXPLICIT | closed form at the site | `crates/geom/src/curves/compose.rs` | not in the M10-8 documents |
| `contact_tangent_parallel` | EXPLICIT | closed form at the site | `crates/topo/src/boolean/contact_verify.rs` | not in the M10-8 documents |
| `enclosing_fillet_swallows_both_leg_carriers` | EXPLICIT | closed form at the site | `crates/profile/tests/review_s2.rs` | not in the M10-8 documents |
| `endpoint_coincidence` | EXPLICIT | closed form at the site | `crates/geom-core/tests/review_m0_pr3.rs` | not in the M10-8 documents |
| `extreme_weight_carrier` | EXPLICIT | closed form at the site | `crates/mesh/src/chords.rs` | not in the M10-8 documents |
| `face_gap_classification` | EXPLICIT | closed form at the site | `crates/geom-core/tests/review_m0_pr3.rs` | not in the M10-8 documents |
| `fillet_enclosing_carrier` | EXPLICIT | closed form at the site | `crates/profile/src/sugar.rs` | not in the M10-8 documents |
| `fillet_offset_circles_external` | EXPLICIT | closed form at the site | `crates/profile/src/sugar.rs` | not in the M10-8 documents |
| `fillet_offset_circles_internal` | EXPLICIT | closed form at the site | `crates/profile/src/sugar.rs` | not in the M10-8 documents |
| `identity_at_interval` | EXPLICIT | closed form at the site | `crates/geom-core/tests/m10_7_r1_retag_probe.rs` | not in the M10-8 documents |
| `mate_axes_parallel` | EXPLICIT | closed form at the site | `crates/editor-core/src/mate/coset.rs` | not in the M10-8 documents |
| `mate_member_rotation_identity` | EXPLICIT | closed form at the site | `crates/editor-core/src/mate/coset.rs` | not in the M10-8 documents |
| `near_zero_weight_carrier` | EXPLICIT | closed form at the site | `crates/mesh/src/chords.rs` | not in the M10-8 documents |
| `offset_axial_edge_on_surface` | EXPLICIT | closed form at the site | `crates/topo/src/offset_axial.rs` | not in the M10-8 documents |
| `offset_torus_carrier_axis` | EXPLICIT | closed form at the site | `crates/topo/src/replace_face.rs` | not in the M10-8 documents |
| `path_arc_continue_on_carrier` | EXPLICIT | closed form at the site | `crates/profile/src/path.rs` | not in the M10-8 documents |
| `path_carrier_identity` | EXPLICIT | closed form at the site | `crates/profile/src/path.rs` | not in the M10-8 documents |
| `path_carrier_meet` | EXPLICIT | closed form at the site | `crates/profile/src/path/arc_fillet.rs` | not in the M10-8 documents |
| `pc_axis_plane_parallel` | EXPLICIT | closed form at the site | `crates/geom-brep/src/intersect.rs` | not in the M10-8 documents |
| `pc_parallel_gap` | EXPLICIT | closed form at the site | `crates/geom-brep/src/intersect.rs` | not in the M10-8 documents |
| `pm_census_confined_carrier` | EXPLICIT | closed form at the site | `crates/topo/src/census.rs` | not in the M10-8 documents |
| `pm_census_ee_gap` | EXPLICIT | closed form at the site | `crates/topo/src/census.rs` | not in the M10-8 documents |
| `pm_census_ee_line_gap` | EXPLICIT | closed form at the site | `crates/topo/src/census.rs` | not in the M10-8 documents |
| `pm_census_ee_parallel` | EXPLICIT | closed form at the site | `crates/topo/src/census.rs` | not in the M10-8 documents |
| `pm_census_ef_cut_gap` | EXPLICIT | closed form at the site | `crates/topo/src/census.rs` | not in the M10-8 documents |
| `pm_census_span_gap` | EXPLICIT | closed form at the site | `crates/topo/src/census.rs` | not in the M10-8 documents |
| `pm_census_ve_line_gap` | EXPLICIT | closed form at the site | `crates/topo/src/census.rs` | not in the M10-8 documents |
| `pm_census_vv_gap` | EXPLICIT | closed form at the site | `crates/topo/src/census.rs` | not in the M10-8 documents |
| `props_meridian_on_surface` | EXPLICIT | closed form at the site | `crates/geom-brep/src/props/curved.rs` | not in the M10-8 documents |
| `props_rim_axis_parallel` | EXPLICIT | closed form at the site | `crates/mesh/src/curved.rs` | not in the M10-8 documents |
| `ps_center_gap` | EXPLICIT | closed form at the site | `crates/geom-brep/src/intersect.rs` | not in the M10-8 documents |
| `pt_axis_plane_gap` | EXPLICIT | closed form at the site | `crates/geom-brep/src/intersect.rs` | not in the M10-8 documents |
| `pt_cap_gap` | EXPLICIT | closed form at the site | `crates/geom-brep/src/intersect.rs` | not in the M10-8 documents |
| `r2_identity` | EXPLICIT | closed form at the site | `crates/geom-core/tests/m10_7_r2_sym_probes.rs` | not in the M10-8 documents |
| `r2_sym_identity` | EXPLICIT | closed form at the site | `crates/geom-core/tests/m10_7_r2_sym_probes.rs` | not in the M10-8 documents |
| `rational_mult_2_carrier` | EXPLICIT | closed form at the site | `crates/mesh/src/chords.rs` | not in the M10-8 documents |
| `rational_mult_p1_carrier` | EXPLICIT | closed form at the site | `crates/mesh/src/chords.rs` | not in the M10-8 documents |
| `rim_circle_axis_parallel` | EXPLICIT | closed form at the site | `crates/topo/src/rim_wedge.rs` | not in the M10-8 documents |
| `ring_outer_locus_gap` | EXPLICIT | closed form at the site | `crates/topo/src/validate.rs` | not in the M10-8 documents |
| `ring_outer_vertex_gap` | EXPLICIT | closed form at the site | `crates/topo/src/validate.rs` | not in the M10-8 documents |
| `rounded_square_with_seam_fillet_matches_explicit_hand_chain` | EXPLICIT | closed form at the site | `crates/profile/tests/path_differential.rs` | not in the M10-8 documents |
| `self_intersection_gap` | EXPLICIT | closed form at the site | `crates/editor-core/src/clearance.rs` | not in the M10-8 documents |
| `shell_walls_antiparallel` | EXPLICIT | closed form at the site | `crates/topo/src/shell.rs` | not in the M10-8 documents |
| `side_cylinders_cosurface` | EXPLICIT | MEASURED 4 / 0 (symbolic / numeric) | `crates/sweep/src/extrude.rs` | plain |
| `side_planes_cosurface` | EXPLICIT | MEASURED 0 / 8 (symbolic / numeric) | `crates/sweep/src/extrude.rs` | — |
| `split_carrier` | EXPLICIT | closed form at the site | `crates/geom/tests/curves/lt_r1_probes.rs` | not in the M10-8 documents |
| `plane_crossing_plane_parallel` | EXPLICIT | closed form at the site | `crates/geom-brep/src/curve_face/plane_crossing.rs` | not in the M10-8 documents |
| `ss_carrier_external` | EXPLICIT | closed form at the site | `crates/geom-brep/src/intersect.rs` | not in the M10-8 documents |
| `ss_carrier_identity` | EXPLICIT | closed form at the site | `crates/geom-brep/src/intersect.rs` | not in the M10-8 documents |
| `ss_carrier_internal` | EXPLICIT | closed form at the site | `crates/geom-brep/src/intersect.rs` | not in the M10-8 documents |
| `tangent_locus_internal_gap` | EXPLICIT | closed form at the site | `crates/geom-brep/src/locus.rs` | not in the M10-8 documents |
| `tangent_normal_parallel` | EXPLICIT | closed form at the site | `crates/geom-brep/src/certify.rs` | — |
| `tangent_on_surface_1` | EXPLICIT | closed form at the site | `crates/geom-brep/src/certify.rs` | A0 |
| `tangent_on_surface_2` | EXPLICIT | closed form at the site | `crates/geom-brep/src/certify.rs` | — |
| `tube_wall_gap` | EXPLICIT | closed form at the site | `crates/sweep/src/revolve/tube.rs` | not in the M10-8 documents |
| `wall_arcs_cosurface` | EXPLICIT | closed form at the site | `crates/sweep/src/revolve/mod.rs` | not in the M10-8 documents |
| `wall_lines_cosurface` | EXPLICIT | closed form at the site | `crates/sweep/src/revolve/mod.rs` | not in the M10-8 documents |
| `witness_on_surface_1` | EXPLICIT | closed form at the site | `crates/geom-brep/src/certify.rs` | plain+A0, A0 |
| `witness_on_surface_2` | EXPLICIT | closed form at the site | `crates/geom-brep/src/certify.rs` | plain, A0; D + early A/B (M10-10) |

## The rule column (M10-8): which mechanism discharges each row

The table's fifth column, per row, from M10-8's fixed shape-report
instrument (`editor-core/tests/m10_8_arc_family_interval.rs`, the
per-predicate table at the nominal of the two-hole plate, R2's filleted
L-bracket and R1's bracket, one column per rung of the rule ladder
`none → A0 → A0+AB_top → A0+C_early → +AB_top`), read as:

- **plain** — discharged by the plain quotient form (M10-7's tier),
  every rung the same;
- **A0** — first discharged by the constant fold (`sqrt(1)^k`,
  `sqrt` of an exact-square dyadic constant), the rule that SHIPS
  (`geom_core::SymRules::shipped`), on one or more of the documents;
  **plain+A0** where the row was partly plain already and A0 moved the
  rest (e.g. `carrier_on_surface_1` on the plate: 108/72 → 180/0
  theorem/numeric);
- **—** — numeric on every rung, or not decided at the nominal;
- **not in the M10-8 documents** — the row's predicate never fired on
  the three documents (the column says nothing about it).

No row reads **C**: rule C's clause-3 fold (`sign_gated`) folds on none
of the three documents at the shipped 256-bit coefficient bound and
moved no ceiling at any bound, so it is built, dial-selectable and off.
No row reads **A/B**: over the top residual they add nothing once A0
has run; per node they reach the plate's nested `sqrt(…)²` at minutes
per replay and are off on cost. The rows that stay numeric on every
rung are the arc family's remainder — `carrier_endpoint_start` /
`_end` on the plate (the rim's `‖q − c‖ = r`, an outer `sqrt` over
nested even-power atoms:
M10's closed `plate-rim-residual-needs-the-wide-coefficient-ring`,
`docs/DOC-LEDGER.md` sweep 13), the
declared tangency `carrier_line_circle` on R2's pad
(`work/sym/declared-tangency-needs-the-registered-identity-door`), and
the real-margin class M10-7 named (`arc_diameter_clearance`:
`work/sym/real-margin-dependency-widening`). `line_span` was listed in
that class until M10-9 read it; it is an IDENTITY, and the section
below says why.

The counts behind the column, at the nominal, theorem/gated/numeric:

| document | predicate | none | A0 (shipped) |
| --- | --- | --- | --- |
| plate | `carrier_on_surface_1` | 108/0/72 | 180/0/0 |
| plate | `newell_plane_residual` | 32/0/8 | 40/0/0 |
| plate | `witness_on_surface_1` | 12/0/8 | 20/0/0 |
| plate | `carrier_endpoint_start` | 32/0/16 | 32/0/16 |
| R2 bracket | `carrier_on_surface_1` | 0/0/243 | 108/0/135 |
| R2 bracket | `carrier_on_surface_2` | 0/0/243 | 135/0/108 |
| R2 bracket | `newell_plane_residual` | 8/0/48 | 36/0/20 |
| R2 bracket | `carrier_endpoint_start` | 44/0/22 | 42/0/24 |
| R2 bracket | `carrier_matches_mapped_source` | 234/0/99 | 225/0/108 |
| R1 bracket | `carrier_on_surface_1` | 72/0/108 | 180/0/0 |
| R1 bracket | `carrier_on_surface_2` | 0/0/180 | 108/0/72 |

The two R2 rows that LOSE theorems under A0 REPLACING the plain form
(`carrier_endpoint_start` 44 → 42, `carrier_matches_mapped_source`
234 → 225) lose them to coefficient freezes at the 256-bit bound — the
folded constants' products grow past it where the opaque atoms' did
not. That variant does not ship: A0 runs in a second walk ALONGSIDE
the plain form, so every plain theorem stays and the fold only adds,
at ~1.8× the cost per leaf where the plain form does not answer; the
bracket's whole-certifying ceiling moves 10.4× (`3.7e1 · ε` →
`3.9e2 · ε`) either way. At 4096 bits nothing freezes even replacing,
at 229 s per leaf against 5.9 s — coefficient growth, not the ring's
heap traffic, which the `i128`-inline integer removed. The bound is the
measured trade (`geom_core::sym::COEFF_BITS`).

## The registered bucket (M10-9): what a constructor's axiom discharges

M10-9 opened the registered-identity door (ERROR-DESIGN E12's
provenance reserve; `geom_core::sym::Sym::register_equal`) and gave the
receipt a third discharge column beside `symbolic_zero` and
`sign_gated`. A row lands in **registered** when the plain form and the
early form both declined and the same walk with the session's registry
applied answers — necessity, not contact, so no row moved out of the
columns above.

**One CONSTRUCTOR ships, with the two same-object identities it
guarantees** (spec §2 amendment A1: the unit of scope is the
constructor, not the identity) — the swept arc carrier's builder:

- the RIM identity `‖q_from − c‖ = r`
  (`sweep::swept::register_rim_identity`), called from the two sites
  that build a circular carrier from a lamina vertex and an extruded
  centre (`swept.rs`'s bottom rim edge, `extrude.rs`'s cylinder wall);
- the SPAN identity `carrier.eval(param_end) = q_to`, componentwise
  (`sweep::swept::register_span_identity`) — E12's reserve's own
  example, same-object because `Curve3::eval`'s `Circle` arm delegates
  to `Curve3::circle_at`, the `Real`-bounded door the constructor calls
  too.

Each proof is in its doc comment (the sagitta closed form; the bulge is
`tan(θ/4)` by definition), each is counted in `registered`, and each
has a planted lie pinned typed at the scalar.

The counts, at each document's nominal, theorem/gated/**registered**/
numeric, door OFF against door ON
(`editor-core/tests/m10_9_evidence_interval::m10_9_per_predicate_split_at_the_nominal`):

| document | predicate | door OFF | door ON |
| --- | --- | --- | --- |
| plate | `carrier_endpoint_start` | 32/0/**0**/16 | 32/0/**16**/0 |
| plate | `carrier_endpoint_end` | 32/0/**0**/16 | 32/0/**16**/0 |
| plate | `carrier_matches_mapped_source` | 180/0/**0**/72 | 180/0/**8**/64 |
| R2 bracket | `carrier_endpoint_start` | 44/0/**0**/22 | 44/0/**20**/2 |
| R2 bracket | `carrier_endpoint_end` | 46/0/**0**/20 | 46/0/**20**/0 |
| R2 bracket | `carrier_matches_mapped_source` | 234/0/**0**/99 | 234/0/**8**/91 |
| R1 annulus | `carrier_endpoint_start` | 8/0/**0**/16 | 8/0/**16**/0 |
| R1 annulus | `carrier_endpoint_end` | 8/0/**0**/16 | 8/0/**16**/0 |
| R1 annulus | `carrier_matches_mapped_source` | 72/0/**0**/72 | 72/0/**8**/64 |
| R2 pad | `carrier_endpoint_start` | 28/0/**0**/32 | 28/0/**24**/8 |
| R2 pad | `carrier_endpoint_end` | 32/0/**0**/28 | 32/0/**24**/4 |
| R2 pad | `carrier_matches_mapped_source` | 144/0/**0**/144 | 144/0/**12**/132 |

Totals, door OFF → ON: plate `registered` 0 → **40**, bracket 0 → **48**,
annulus 0 → **40**, pad 0 → **60**. Every other row is unchanged on
every document, and `symbolic_zero` is identical door on and off (plate
723, bracket 790, annulus 248, pad 368). Three rows are worth naming
because they are the ones the door was expected to reach and does not:

- **`carrier_on_surface_1` / `_2`** — unchanged. These rest on
  `u_ref·u_ref = 1`, which needs the SQUARED identity `v·v = r²`; the
  two registrants state the unsquared distance and the far endpoint,
  and the three are different nodes.
- **`carrier_matches_mapped_source`** — only partly reached (8, 8, 8,
  12), and **it is what bounds all five measured documents, door open
  and door SHUT** (read as the over-band set at ceiling + δ). It is the
  fenced SCAFFOLDING residual, the carrier against the `MappedCurve`
  pushforward at the certifier's own samples: an identity between two
  INDEPENDENTLY BUILT objects, which is not what a node alias can
  reach (`work/sym/plate-ceiling-is-now-the-scaffold-pushforward`).
  The share the door DOES reach is one per curve — the `i = 0` sample
  of the nine-sample schedule, where the mapped source evaluates to its
  own start vertex verbatim. The other eight per curve are not reached:
  the mapped source spells the arc through `atan`/`sin`/`cos` atoms
  (`geom-brep`'s `SketchSegment::eval`, anchored on `a` rather than on
  the centre) while the carrier spells it through the sagitta closed
  form, so the two normal forms meet only where the trig collapses.
- **`carrier_line_circle`** — unchanged (R2's pad, 24 numeric at the
  nominal, door on or off). The `Fillet(r)` step declares the tangency
  and the emitted VERTEX is the constructor's own node
  (`path.rs:2605` stores `trims.t2` verbatim), but the CENTRE the
  predicate asks about is re-derived by `build_seg` from `(a, b,
  bulge)` (`seg.rs:140-148`) and the constructor does not hold the far
  endpoint that closed form needs
  (`work/blend/fillet-tangency-is-not-the-constructors-node`).

## The form-level bucket (M10-10): rule D and rules A/B per node

M10-10 built the mechanism the row above said was owed — algebra, not
registration: rule D (`geom_core::sym::SymRules::trig_of_atan`)
rewrites `sin`/`cos` of `q · atan(X)` to closed forms in `X` and
`sqrt(1 + X²)`, and rules A/B per node (`early_ab`, made linear and
bounded) close the ring, with the zero normalization the reduction
needs. The buckets, at each document's nominal, theorem/gated/
registered/numeric, algebra OFF (M10-9's tier, `without_the_algebra`)
against ON (`m10_10_pins_interval`,
`m10_10_evidence_interval::m10_10_the_four_residuals_rendered_at_the_nominal`):

| document | predicate | OFF | ON | bucket |
| --- | --- | --- | --- | --- |
| plate | `carrier_on_surface_2` | 108/0/0/72 | 180/0/0/0 | **D + early A/B** (theorem) |
| plate | `witness_on_surface_2` | 12/0/0/8 | 20/0/0/0 | **D + early A/B** (theorem) |
| plate | `carrier_matches_mapped_source` | 180/0/8/64 | 180/0/72/0 | **D + the door** (registered: rule D meets the trig, the rim identity closes it) |
| plate | `pcurve_map_residual` | 0/0/0/36 | 0/0/36/0 | **D (A1's `atan2` and half-π folds) + the door** (registered: the chart's phase `atan2(0, r²/sqrt(r²))` folds to the zero form as a syntactic fact, `cos π` on the negative frame to −1, and the rim identity closes the rest; M10's closed `pcurve-chart-phase-is-atan2-of-the-start-radial`, `docs/DOC-LEDGER.md` sweep 13) |

The five ceilings under the shipped set (three ε rows, the over-band
set at ceiling + δ; `m10_10_pins_interval`):

| document | M10-9 | M10-10 | bounded by |
| --- | --- | --- | --- |
| two-hole plate | `7.81e2 · ε` | 0.2368 / 0.2631 / 0.2631 of its REAL study (ε = 1e-6 / 1e-9 / 1e-12) | `assert_bound`'s ENCLOSURE — dependency widening of the study's own web margin (`work/sym/real-margin-dependency-widening`): the margin is affine, `1e-4 ± 1.6e-4·s`, positive over the whole box below `s = 0.625`, its enclosure at the ceiling `[−2.09e-9, 2.00e-4]` widened ~6e-5 each side. No identity residual bounds the plate any more; the LEAVES certify up to the real flip at 0.625 |
| R1 annulus | `7.81e2 · ε` | 0.6963 / 0.8416 / 0.8415 of its real study | `dihedral_wedge` at `1e-6`, `arc_diameter_clearance` at the finer rows — the same widening class (`arc_diameter_clearance` cannot be zero for any `r > 0`: the widening finding's second site), not flips |
| R2 link | `4.93e2 · ε` | unmoved | `carrier_matches_mapped_source` — the term/coefficient BUDGET freezes the carrier frame's two squared components (`sqrt(Σ)` over frozen squares) at any affordable width; the per-node cap is a cost wall, not a reach (512 → 4096 leaves ceiling + δ byte-identical; 32,768 terms / degree 256 leaves the bracket unchanged at 16× the cost) |
| R2 filleted bracket | `3.87e2 · ε` | unmoved | `carrier_matches_mapped_source` — both components freeze before squaring; as the link |
| R2 rounded pad | `2.08e3 · ε` | `[2.4990e3, 2.5010e3] · ε` | `line_span` (identity-shaped, below): a `Min` over frozen 60-term, degree-16 products |

**The reach is the unit bulge.** Every document above authors its
arcs through `LoopProgram::Circle`/`CircleSplit` (kernel bulge `1`).
A LITERAL bulge other than 1 leaves residue (R1's circular-segment
boss at bulge 2 stood at `carrier_matches_mapped_source` 6 of 54 and
`carrier_on_surface_2` 27 of 90 numeric with its ceiling unmoved until
SYM-5's rule E; it is 0 of 54 and 9 of 90 now and the ceiling has moved
`8.2611e2 → 9.3559e2 · ε`), and
a PARAMETER bulge was outside the mechanism until the carrier's span was
spelled as the stored sweep signed by the arc's decided turn (`sweep`'s
`arc_span`): it now shares the pushforward's `atan b` atom, and what
stands at such a bulge is the coefficient ring (R2's D-tab at
`fl(0.4)`: `3.52e2 · ε` either way), the term budget and the sign of
the apothem — `work/decide/rule-d-reaches-the-unit-bulge-only`.

**Two more of the link's decisions on the term budget** (2026-09-25).
Spelling the span from the turn sends two `carrier_on_surface_2`
decisions on the link from the door to `numeric`. Both are sample 3 of
the two edges on the end arc whose bulge is `tan(½·atan2(…))` over
`cos(2·atan2(…))`, indices 57 and 66. Their walks freeze on terms: the
causes read `{Terms: 2, Degree: 3}` with rule G shut and
`{Terms: 6, Degree: 3}` on the ladder's render. A 512-bit ring does not
take them back. A session budget of 32,768 terms and degree 256
(`max_terms`/`max_degree`, a local patch, reverted) leaves both numeric
at `{Terms: 2, Degree: 3}`, so what freezes them is not the session's
term budget. The render is `m10_10_evidence_interval` at
`CAD_M10_10_DOC=r2_link CAD_M10_10_RETRY=default CAD_M10_10_PROFILE=1
CAD_M10_10_DUMP=<file>`, and
`work/decide/rule-g-trades-sixteen-of-the-links-carrier-on-surface-2`
places them among the link's other moves.

`line_span` and `contact_at_shared_vertex` were measured under the
new rules too: unmoved (`line_span` 0/0/0/8 on the plate at the
nominal; on the pad it is what bounds the document now). Neither is
trig, so rule D does not apply, and both operands are built inside the
funnel from re-derived segments, so neither A/B per node nor the door
reaches them — the same class as `carrier_line_circle`.

## Two identity-shaped predicates the class column mis-filed

M10-9's fix pass, reading the over-band set at ceiling + δ rather than
one drive's first refusal, found two predicates that were counted as
real margins and are not. Neither is REACHED by the door — both are
listed here so the next unit's scope is honest about what is left.

- **`line_span`** (`crates/profile/src/seg.rs:193-196`) — margin
  `min(t, L − t)` with `t = (q − a)·û`. On a fillet the point `q` it is
  asked about is the tangency FOOT, and `line_arc` builds that foot as
  `line.a + line.unit · (C − line.a)·line.unit` (`seg.rs:509`) at a
  place the construction has already put at the leg's END. So `t = L`
  by construction and the margin is IDENTICALLY zero: an identity
  residual whose two sides are dependency-widened, straddling zero for
  exactly the reason an identity does, and reported as a real margin
  only because a widened identity and a real coincidence look the same
  from the funnel.
- **`contact_at_shared_vertex`** (`crates/profile/src/validate.rs:1407`)
  — the second spelling of the same identity: the endpoint contact
  `line_span` classified is then measured against the shared vertex it
  IS. `coincident` on two spellings of one point.

Under M10-9's tier neither bounded any of the five measured documents
(that was `carrier_matches_mapped_source` on all five); under
M10-10's, `line_span` is what bounds R2's pad, at
`[2.4990e3, 2.5010e3] · ε`, once the scaffold residual there is
discharged. Neither is reachable
by a node alias as the profile stands: `q` is built inside the funnel,
from the segment the funnel re-derived, so the constructor holds
neither operand. They belong to the same class as
`carrier_line_circle` — an identity the representation loses on the
way in — and not to the real-margin class.

## Re-homed at M10's exit sweep (2026-09-13)

Here because it is the tier's own reference: 105 rows of evidence that
`geom_core::sym`'s module docs summarize and cite by name.

From `work/m10/` at M10's close (`docs/DOC-LEDGER.md` sweep 13; the walk and the directory are recoverable at the SHA it names). The id is unchanged.

## Closed (2026-12-24, tracker clean-up): not wanted

It is a table of what the tier reached at M10-7, not work, and nobody has kept it: it lists 104 names against some 480 today, its two greps no longer match because K names are typed enums now, and its counts predate most of the tier's rules. The live question it was cited for, which identity still bounds a document, is `plate-ceiling-is-now-the-scaffold-pushforward`.
