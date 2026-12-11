# Review of PR 9005 — `a-vanishing-sine-is-posed-at-the-band-before-any-division`

Frozen head `b88ff13976e935869e8c271021db2cfedd40c9be` (the checkout was that sha).

**Base used for every base-against-head comparison: `2c357c9f08`**, the `origin/main`
commit the head merges, so the comparison is exactly the PR's diff (23 files,
+673 −487). The brief names `0b4ea1f793`, the lane's older fork point; main moved
between the two and I did not build that one. Where the PR body says "red on
`0b4ea1f793`" I verified "red on `2c357c9f08`".

## VERDICT: APPROVE-WITH-FIXES

The code does what the unit says at the vertex section and at the fans, and the
apex-meeting re-posing is genuinely good (measured exact to ~30u at every tilt).
What needs fixing before it lands is the report to Ev (the newly refusing class
is wider than stated, and a ruling of Ev's that the tree recorded is reversed
without being named) and the rows (three of my mutants, including the lever
swapped for 1, survive the whole per-PR suite).

## Findings

### MAJOR

**M1. The newly refusing class is wider than the PR body states it, and the body does not say it reverses the PR 4812 ruling the deleted sentence recorded.**
`crates/topo/src/vertex_section.rs` (`read_sections`; module doc lines 31–37), PR body "Newly refuses".
Confidence: **sure** on the width, **likely** on the ruling. **DEMONSTRATED.**
The body's two bodies reproduce exactly (φ 2.2, ψ 1e-5, l 175 and 270: base `Ok`,
head `SliverSection{vertex_section_side}`, stored offset `1.3771115516e-14`). But
a 330-body grid at seven tolerances finds **13 Ok→Err, not 2**, and none Err→Ok:

| ε | Ok→Err | bodies (cylinder split, plane through the seam vertex, origin `l` along the rim) |
|---|---|---|
| 1e-9 | 4 | φ 2.2 ψ 1e-5 l 175, 270; **φ 0.7 ψ 1e-5 l 150, 175** |
| 1.5e-9 | 3 | φ 0.7 ψ 1e-5 l 150, 175; φ 0.7 ψ 3e-5 l 700 |
| 3e-9 | 1 | φ 0.7 ψ 1e-6 **l 30** |
| 1e-8 | 1 | φ 0.7 ψ 3e-6 l 400 |
| 1e-10 | 4 | φ 0.7 ψ 3e-5 **l 30**, 125; φ 2.2 ψ 1e-4 l 175; φ 2.2 ψ 1e-5 l 100 |
| 1e-6, 1e-12 | 0 | |

So the class is not "ε 1e-9, an origin far along the rim": it runs over ε from
1e-10 to 1e-8, dihedrals 1e-6 to 1e-4, and origins as near as 30 m. Every one has
the stored reading between 1.0ε and 1.7ε, and every base `Ok` was tier-3 valid.
The body's "at ε = 1.5e-9 both bodies build" is true of its two bodies and three
others newly refuse there. Separately: base's module doc said the charged arm
existed by "Ev's decision on PR 4812: a reading within the kernel's own
resolution refuses nothing that builds" (Ev there took option A, "nothing that
certifies today can start refusing"). Head deletes that sentence, the only
citation of it in the tree, and the PR body never names PR 4812; the class above
is exactly a reading within the kernel's resolution refusing what built.
Command: `review/PR-9005/probe_far_stated_planes.rs.txt` added to
`crates/sweep/tests/all.rs` on both trees, `CAD_TOLERANCE_EPS=<ε> cargo nextest run
--profile ci --ignore-default-filter -p geom -p geom-brep -p sweep -p topo -E
'test(/review_probe_9005/)' --no-capture`, outputs diffed per body.

**M2. No row pins the sine's lever: the lever swapped for 1 survives everything.**
`crates/topo/src/vertex_section.rs` (`posed_apart`; `tests::a_sections_sine_is_posed_at_the_walls_reach`).
Confidence: **sure**. **DEMONSTRATED** (surviving mutant).
Mutant: `|arm| Margin::levered(sine, arm)` → `Margin::of(sine)`. It passes the
whole per-PR fast set of geom, geom-brep, sweep and topo (11574 passed, 0 failed)
and every row of the touched files with the slow set included. The row named for
the lever cannot see it: its wall's reach is about 1.39, its ψ is `3·10ε/√2 =
2.1e-8`, and a unit lever reads that past `10ε` just as the reach does (the row's
doc says only that "a tenth of the reach" would leave it in band). The unit's own
tier note says the lever "has to be the consumed extent"; nothing holds it there.
A second mutant, the pose decided for the first entered face only, also survives
the same runs: no row has two entered read faces whose poses differ.

**M3. The apex meeting's rows are blind to the error the deleted gate guarded; rounded cosines survive.**
`crates/geom-brep/src/intersect.rs` (`cone_cone_apex_meeting`; `apex_fan_rows::near_coaxial_fans_stay_on_both_cones`), `crates/topo/src/boolean/fan.rs` (`rows::on_both`).
Confidence: **sure**. **DEMONSTRATED** (surviving mutant, measured wrong value).
Mutant: `cos_diff = c1 − c2` (the rounded cosines the doc says read the rulings
"`~u/δ` more" off). It passes the full fast set (11574/11574) and all 50 apex,
fan and apex-plane rows. Against an exact reference it places the rulings
`2.7e8·u` off at tilt 1e-8 and `2.3e14·u` off at 1e-14, the same as the old form;
head's form is within 34u at every tilt from 1e-3 to 1e-14 (2000 random pairs).
The rows check `d·aᵢ/‖aᵢ‖ − cos αᵢ ≤ 8u`, which fixes a ruling's azimuth only to
`8u/tilt`: at the row's tilt of 1e-15 any direction on one cone passes for the
other. `fan::conditioned` was deleted because the formula is now exact; that
exactness is what no row can see regress. (My plain-cross mutant, one part of the body's "old form", is killed by the
geom-brep row alone; the fan grid and the fan rows pass it.)
Command: `review/PR-9005/apex_exact_reference.py`; mutants under one build,
`REVIEW_MUT=5 cargo nextest run --profile ci -p geom -p geom-brep -p sweep -p topo`.

### MINOR

**m4. `skew` is the unit normal's rounding in every production reading (S8 falsified as stated).**
`crates/topo/src/vertex_section.rs` (`skew`, `read_sections`).
Confidence: **sure** on the measurement, **likely** on the reading of the principle.
Instrumented over the grazing-plane, torus-door and Boolean probe rows: 327
readings, 92 with nonzero skew, every one with `skew / arm` between `1.57e-16` and
`1.92e-16`, one to two ulps of a unit normal; the largest effect on a reading is
`2.6e-13 m`. Base's doc said so ("to the rounding of the unit normal's
construction"); head re-words the doc to "up to that turn" and keeps the
quantity. Deciding the reading at `offset ± skew` is then a rounding bound read
and decided at `f64`. Only the unit row's artificial `1e-6` turn makes it
geometric.

**m5. `section_cert::cone_cone` calls the apex meeting on an undecided axis pose.**
`crates/topo/src/boolean/section_cert.rs` (`cone_cone`, called from the `AxisPose::Undecided(_) | AxisPose::Other` arm with `parallel = false`).
Confidence: **sure** it is reachable by reading, **unsure** of the consequence. BY-INSPECTION.
`cone_cone_apex_meeting` divides by `det ∝ ‖a₁ × a₂‖²` and its doc says the
caller decides the axes are not parallel. `fan` and `join` do (`axes_apart`);
this third caller, whose signature the PR changed, does not, and also passes
`−two.a`. The body lists it as a caller and does not say its pose is undecided.

**m6. The sine's refusal does not name the tangency.**
`crates/topo/src/boolean/mod.rs` (`decision_words`), `vertex_section.rs` (`posed_apart`).
Confidence: **sure**.
A plane tangent at the torus saddle renders "whether a vertex of one solid on
the plane of a face of the other lies on the section that plane cuts in a face
at the vertex is undecided: margin 0e0 lies within the zero band (±1e-9)". The
margin is the levered sine, not a distance from a section; a definite Zero is
called undecided; "tangent" appears nowhere. The recourse ("clearly meet or
clearly stand apart") works when followed off the plane; turned past the band
(30ε) the pair ends at `GermSectionUnbuilt`, the torus lane's own limit.

**m7. Three re-stated rows are weaker than what they replaced, on guarantees that still hold.**
`crates/sweep/tests/a_vertex_on_a_grazing_plane.rs` (`a_far_stated_planes_section_reading_is_the_stored_planes`, `a_slab_tangent_at_a_torus_saddle_refuses_on_the_tangency`), `crates/sweep/tests/germ_plane_torus_frame.rs` (`a_touching_plane_keeps_its_on_carrier_refusal`).
Confidence: **sure**.
The far-stated row dropped "at the default band ψ = 3e-4 builds at every origin"
and now accepts any `Err(_)`; that guarantee still holds on head (7 of 7 origins
from 1100 to 2600 build, valid). It asserts nothing unless a row happens to end
at `SliverSection`, and counts none. The saddle row's 30ε leg asserts only "not
`VertexOnSection`". The touching-plane row lets each op of S2 and V1 end either
way, matched by `e.contains("vertex_section_sine")`, requiring one.

**m8. The section's sine is itself not well conditioned on a thin wall framed far along its axis.**
`crates/topo/src/vertex_section.rs` (`section_sine`, through `geom_brep::implicit_gradient`'s plain `axial_radial`).
Confidence: **likely** (measured on a Python port of the formula, not through the kernel). Not a regression: base charged it only `direction_rounding(1)`.
The wall's normal is a rejection of `p − origin`, so its direction rounds by
`u·|p − origin|/r`. On a definite sine (`sin ψ·L` at 2.5 bands): r 1 m, L 500 m
0.4 %; r 5 cm 7 %; r 1 cm 36 %; r 1 mm a factor of 5, more than the band.
`review/PR-9005/section_sine_exact_reference.py`.

### NOTE

**n9. The hosted run on the frozen head is red.** Confidence: **sure**. `gate ok`
failed because `slow set (the tests this diff adds or edits)` failed 3 of 60:
`the_boolean_reads_a_grazing_vertex_against_its_section`,
`every_withdrawn_tolerance_stays_withdrawn`,
`the_square_wall_arm_agrees_with_the_traced_section`. All three are red on base
(the first with the same text; the other two I checked only as red).

**n10. Reds the body does not list, all red on base too.** Confidence: **sure**.
`geom-brep::all recourse_roster::every_decided_name_is_read` (`WALL_FRAME` not a
declared carrier), `a_plane_moved_to_a_cone_apex::a_cap_moved_off_a_frustum_wedge_apex_plans_its_wall_edge`,
and at ε 1e-6 `the_split_reads_a_grazing_vertex_against_its_section` and
`germ_plane_torus_frame::a_band_pose_under_the_tubes_top_reaches_the_donuts_door`.

**n11. The sweep's pattern cannot match a sine formed as `√(1 − c²)`.** Confidence:
**likely** these are owed a look, **unsure** which unit holds them. Production
hits: `geom-brep/src/row_contact.rs:360` (`shared_row_crossing`, a levered sine
decided positive, quantised at `1.5e-8·√k` near parallel),
`curve_pair/polish.rs:209`, `pair_section/cones.rs:850`, `extent.rs:1783`, and
the body's own `circle_torus.rs:695`. No production division by a cross
product's length turned up in the three crates.

**n12. The `interval` job was skipped** on a diff whose changed functions are
generic over `ScalarLanes`. Confidence: **sure** it was skipped, **unsure** it matters.

**n13. `running::cross` also has a caller in `geom-brep/src/pcurve_cache.rs:14110`**,
beside the body's "implicit and conic". Confidence: **sure**.

## Per claim

- **S1** — stands for `vertex_section`, `fan` and `join` (executed: pose-skipped mutant red; read for the rest); **not for `section_cert::cone_cone`** (m5, read only). The lever is the entered face's reach read from below and above, which fits the README's "acts on every sign"; that it is the right extent is unpinned (M2). `geom::frame` has no division. `torus_arms` is unchanged.
- **S2** — partly falsified. No rounding bound is left at these sites except `skew` (m4). The offset and the apex meeting are well conditioned (executed). The sine is not on a thin far-framed wall (m8, port only).
- **S3** — stands (executed): `crates/geom-core` has no diff, so no door added, deleted or moved into. Callers removed: `vertex_section` (`divisor`, `quotient`, `with_charge`, `select_le_zero` on `Rounded`, `toward_zero`, `direction_rounding`, `running::cross`, `exact_vec`, `resolved_as`, `plane_offset_rounded` ×3), `fan` (`direction_rounding` ×3), `geom::frame` (`running::dot`, `exact_vec`), `classify` and `held` (`plane_offset_rounded`). Remaining: `divisor` in `half_angle`; `quotient` ×12 in `ruling`; `direction_rounding` in `conic_quadric`; `with_charge` in `curve_face/pose`, `spline_trim`; `toward_zero` in six files; `resolved_as` ×3 in `chord_join`; `cross`/`dot`/`exact_vec` in `implicit`, `conic`, `pcurve_cache`, `props/curved`.
- **S4** — the stated bodies and the mechanism stand (executed); "exactly as the PR body states it" is **falsified** (M1). Head's refusal is honest: the stored reading is in band. Cone wall (78 bodies per ε) and the Boolean door (24 per ε) moved nothing Ok→Err; a torus or sphere wall at the split is refused at the gate on both trees and was not built.
- **S5** — stands (read, and consistent with the probe): `plane_offset` is a compensated dot (`difference_dot`), and the refusal's margin equals the probe's own offset over `sin ψ` to 11 digits. Whether the clause applies is arguable: the quotient is singular at the tangent pose and no re-posing removes that; what was re-posed is the numerator's rounding. It is ratified text, so the reading is Ev's.
- **S6** — the new refusals are true of their bodies (executed); the sine's does not name what it found (m6); the touching-plane row is weaker (m7).
- **S7** — stands (executed on the formula against an exact reference, 2000 pairs, apertures up to 0.95 of the tilt apart; read for the callers). I did not build two-cone bodies base against head.
- **S8** — **falsified** as stated (executed, m4).
- **S9** — the two listed mutants I re-planted go red (pose skipped: saddle and touching-plane rows; `skew` dropped: `the_doors_normal_is_held_against_the_tables`). Three of four of mine survive (M2, M3). The deletion of `an_unadmitted_section_reading_offers_no_lever_at_either_door` is justified by the code that went; three re-statements weaken (m7).
- **S10** — the sweep's dispositions stand (read); its blind spot is n11.
- **S11** — stands (executed) against `2c357c9f08`: all nine listed reds are red there; four more are too (n10).
- **S12** — `test (kernel)`, steps 1 to 19 green or skipped by design (16, 19): build of geom, geom-brep, sweep, topo, test-utils, gate-features; default ε 11118 passed, 3133 skipped (and a 17-test timing re-run); ε 1e-6 and 1e-12, 7514 passed each, 6088 skipped; doc-tests of the six packages (geom 10 + 17, geom-brep 16 + 27, sweep 2, topo 19 + 34). It did not run the slow set (its own job ran 60 at the default ε only, red, n9), any other crate, the `interval` job, the python suite or the demos. Locally: the rows of the touched files with the slow set, 78 tests, at 1e-9, 1e-6 and 1e-12. No red that base does not have at 1e-9 and 1e-6. At 1e-12 the two reds are base's 1e-9 reds (base not run at 1e-12), and `a_general_pose_builds_to_its_volume` was stopped past 600 s.

## Spec deviations

- `square_pose` / `square_folds` left charged: **reported**, with a filed `design: true` row.
- `resolved_as` stays, doc only: **reported**.
- `skew` kept: **reported** (per the unit row), but its nature is not (m4).
- The PR 4812 ruling reversed and its sentence deleted: **SILENT** (M1).
- The third caller's undecided pose: **SILENT** (m5).
- The far-stated row's dropped "builds" assertion: **SILENT** (the body says "re-stated", not that a holding guarantee went).

## Style

Questions exercised: Q1 (prose grep and data grep over the touched files), Q2,
Q3, Q4, Q5, Q6, Q7, Q8 (`vertex_section.rs` read end to end; it is not the
largest touched file, `join.rs` and `intersect.rs` are, and I read only their
diffs and callers).

- **Q3** `crates/geom-brep/src/intersect.rs` `near_coaxial_fans_stay_on_both_cones`: the tilts 1e-14 and 1e-15 add nothing; below `8u` of tilt the second cone's check passes for any ruling of the first. **sure.**
- **Q3** `crates/topo/src/boolean/fan.rs` grid row: equal apertures in the `x–y` plane make `cos_diff` and `s·δ` zero, so the grid exercises neither term the re-posing is about. **sure.**
- **Q3** `a_far_stated_planes_section_reading_is_the_stored_planes`: `Err(_) => {}` and no count; at ε 1e-6 and 1e-12 it may check validity alone. **likely.**
- **Q1** `fan.rs` `rows::on_both` is the geom-brep row's residual check written again (`4.0 * f64::EPSILON`, same expression). Class: test oracles restated per crate; look also at `join.rs` `apex_plane_rows`. **sure.**
- **Q1** `"bool_fans_coaxial"` is now decided at two sites (fan, join) with two refusal mappings (`Coincide::Sectors`, `Coincide::Section`) under one name and one `decision_words` entry. **likely.**
- **Q2 / Q4** `vertex_section.rs` `skew` doc: "up to that turn" replaces "to the rounding of the unit normal's construction" over unchanged code; the doc rotted toward the claim, the code stayed. **sure.**
- **Q4** the deleted PR 4812 sentence: the code drifted from something recorded as meant to hold, and the deletion erased the record (M1). **likely.**
- **Q5** `VertexRefusal::Section` now carries three different findings (in-band distance, definite tangency, undecided sine) under one variant and one subject. **sure.**
- **Q5** `VERTEX_SECTION_SINE`'s doc says "(dimensionless)" of a margin that is levered, so metres. **sure.**
- **Q6** the body's measurements (3u on both cones, the 442-body battery, the per-decision meter) rest on a patch "not committed"; nothing re-measures them and no claim site says why not. **sure.**
- **Q6** the fold-drift row's table of drifts (15.99, 17.76 bands) is a measurement in an issue file with no guard; acceptable for an open issue. **unsure.**
- **Q7** the door computes the offset with one normal and the table reads another, then straddles their difference; reading the offset with the table's normal would need no `skew`. **likely.**
- **Q7** `posed_apart` returns `()` and the caller keeps the sine; a posed sine as a type would make "divide only on the definite arm" unrepresentable to break (the pose-skipped mutant is one deleted line). **unsure.**
- **Q7** `VertexRefusal::Reach` maps to `ClassificationInvariant` at the Boolean; if a finished face can lack a boundary reach (a seam-only face), that is a kernel-defect label on an input. **unsure.**
- **Q7** `axes_apart` returns `bool` for `!= Zero`, so a negative sign of a norm reads "apart". Harmless today. **unsure.**
- **Q8** `vertex_section.rs`: the module doc's first three paragraphs still read cleanly against the code; `read_kind`'s doc is twice its body. **sure.**

## Rubric

- **Idiom and structure: 4.** One pose function, one lever read both ways, the charge machinery gone; `skew` and the three-in-one `Section` variant are the rough edges.
- **Test quality: 2.** Lever→1, pose-on-first-face and rounded-cosine mutants all pass 11574 tests; three re-stated rows got weaker.
- **Doc and comment honesty: 3.** The apex-meeting doc is accurate and checkable; the `skew` re-wording and the deleted PR 4812 sentence go the other way.

## What I executed and what I only read

Executed:
- Head and base builds, CI's profile env and opt-0 wrapper, targets outside the worktree (`Compiling topo`/`sweep` seen on both).
- Far-stated-plane probe: 330 bodies × 7 tolerances × 2 trees (4620 runs); saddle and far-family probe, 18 bodies, head.
- Apex meeting against an exact reference: 2000 pairs × 4 variants (Python port, mpmath).
- Section sine against an exact reference: 2400 poses (Python port).
- Mutants: 6 planted (2 of the body's, 4 mine); 3 killed, 3 survive. Survivors run against the full fast set (11574 tests each).
- `skew` instrumented: 327 readings.
- Touched rows with the slow set: 78 tests at each of 3 tolerances on head; 13 red-candidates at 2 tolerances on base.
- CI: check-runs list, both jobs' step records and logs.
- Sweeps: charge-door callers base against head; `√(1 − c²)` and division-by-cross-length over topo, geom, geom-brep.

Read only: `join.rs` and `section_cert.rs` call sites, the gate lists, the audit
rows, the two filed work rows, `torus_arms` (no diff), the README and DESIGN
clauses, the PR 8299 text, PR 4812's comments.

Not done: bodies of two cones through one apex base against head; the whole slow
set of topo and sweep; base at 1e-12; anything on `0b4ea1f793`.

Isolation: I read no other review of this PR, no review branch, and no PR
comment. I read `briefs/review-sine-pose.md` only on `oneround/briefs`.
