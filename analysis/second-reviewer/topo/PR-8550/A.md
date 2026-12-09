# Review of PR 8550 (`topo/glued-class-read`) at frozen head `d6d99c79e6`

**Verdict: APPROVE-WITH-FIXES.**

The class reading is sound where I could attack it, and it closes the P0 in the cases I built. Two things should be fixed before merge: a slow-set row this PR turns red that CI did not select (M1), and the refusal side of the new reading being almost unpinned by the PR's own rows (M2).

Probes and env-switched mutants are pushed to `topo/review-8550-18c83545` (head `1b79d955f7`, three commits on the frozen head). `/home/user/topo-rv8550-R2-target` is deleted.

## Disclosures

- **Baseline build**: my baseline is the frozen head plus `RV8550_MUTANT` / `RV8550_PANIC_NO_KEPT_WEARER` switches that are inert when unset. It is not a byte-identical build of the head.
- **CI**: taken from the check-runs at the frozen SHA, not re-run in full. Closure lane green (8911 passed); kernel lane red on exactly three slow-set rows.
- **Not run locally**: the 3 editor-core closure rows (that build died when the shared disk filled), the full sweep and editor-core suites, and the full three-ε sweep.
- **Process kill**: early on I killed my own first build with a `pkill -f` pattern, while holding the build slot. Nothing of another lane's was running under it, as far as I could tell.
- **Disk**: the shared volume hit 0 MB during my Build B. I freed only my own `incremental/` directory.
- **Lane isolation**: no glimpse of any other `topo/review-8550-*` branch, reviewer directory, or PR comment after 19:00Z.
- **Line numbers**: all citations are frozen-head lines.

## MAJOR

**M1. The PR turns a slow-set row red, and CI did not run it.** (sure, executed)
- The row is `policy_lane::origin_census::every_production_edge_certification_names_its_origin`.
- It fails with exactly one violation: `src/boolean/ops.rs:7044: one_record::mint`.
- Cause: the scanner's `DOORS` list contains `"mint"` (`crates/topo/src/policy_lane.rs:364-372`), and `one_record` is not in `NOT_DOORS` (`:378`). The new function's name collides with the certification-door census.
- I ran the same test binary against three source trees: frozen head FAILED, base `bf478b5cd9` ok, my branch FAILED (same hit, shifted to line 7053).
- No `work/` row names this test. The PR body's "three red slow-set rows, none this PR's" is therefore incomplete: there is a fourth, and it is this PR's.

**M2. The refusal side of the class reading is barely pinned.** (sure, executed)

Each mutant below was run with the rest of the code at head.

| Mutant | What it removes | Result |
|---|---|---|
| `never_refuses`, `in_band_holds`, `glue_keeps_either`, `no_vertices` | — | caught by the PR's rows (`no_vertices` by one row; `glue_keeps_either` by the fold row and the forged-record row) |
| `curved_unread` | curved arm always Unread | caught: 35/35 sweep closure rows go red |
| `no_description_plane` | plane description reading | survives full topo lib |
| `ignore_facing` | facing turn | survives full topo lib |
| `no_edge_samples` | edge interior samples | survives full topo lib |
| `first_holding_kept` | `kept_of` choice | survives full topo lib |
| `worn_outside_ignored` | worn-outside rule | survives full topo lib |
| `no_cell_plane` | plane cell reading | survives full topo lib and my probes — it is redundant with the description reading on every fixture I built |
| `region_zero`, `no_region`, `unread_holds`, `no_cell_curved`, `cyl_no_tilt` | curved arm's refusal side | survive the PR's topo slice and all 35 sweep closure rows |

- "Survives full topo lib" means 3964 passed, with only the same baseline reds plus the seed-random square-search row.
- So the curved arm's holding side is pinned by the closure rows, but nothing pins that it ever refuses. Only vertex reading and "in band refuses" are pinned on the plane arm.
- Rows that would pin these are on my branch, in `crates/topo/src/one_record_rows.rs` under `mod rv8550_r2`:
  - `the_curved_arm_refuses_on_the_region_reading_alone` — holds at 0.5ε, InBand at 1.6ε, Definite at 20ε, Unread for plane against cylinder.
  - `planes_whose_cells_hold_but_whose_descriptions_stand_apart_refuse`
  - `planes_facing_apart_read_the_turned_chart`
  - `a_tilted_axis_reads_at_the_faces_reach`
- An end-to-end curved row through the Boolean was not reachable. Three stacked rods with radii stepping 0.8ε escalate earlier (vertex-on-face in band) and never reach the class door (`crates/sweep/tests/rv8550_r2_curved_fold_probe.rs`). The in-crate row is the practical pin.
- Still unpinned by any row, mine included: the worn-outside rule, the `kept_of` choice, and the curved arm's cell reading.

## MINOR

**m1. The cone arm of `displacement_over` is unsound for directed axes.** (sure, executed)
- `crates/geom-brep/src/carrier_eq.rs` ~975-993 uses `line_tilt = min(|a1−a2|, |a1+a2|)`, which is right for a line but wrong for a cone's directed axis.
- Opposite-nappe cones: bound 0, true distance 1.0. Obtuse axes: bound 0.363, true distance 1.0 (`the_cone_bound_reads_zero_between_opposite_nappes`).
- The doc on `displacement_over` (`:1012`) claims a bound.
- Inside `mint` the single-nappe cell reading backstops it, but M2 shows no row pins that reading.
- No counterexample for spheres, cylinders, tori (worst excess −2e-15 over a randomized search) or for cones with axes within a right angle.

**m2. The glue silently skips a pair when no result face wears the kept record.** (reach: sure, executed; harm: unsure)
- `let kept_face = wearing(kept)?;` at `crates/topo/src/boolean/ops.rs:7024` returns no token and no refusal while moved faces exist.
- My tripwire fired with moved faces present in at least four passing topo rows, for example:
  - `a_keel_on_the_floor_subtracts_as_a_slit::a_face_glued_to_the_slit_floor_merges_its_two_edges` (1 moved face)
  - `fused_into_live_cells::every_fused_vertex_of_the_lattice_corpus_settles_on_a_live_cell` (2)
  - `a_ring_crossed_along_its_line…::a_pyramid_beside_the_ray_unites…`
  - `a_vertex_read_again_classes_every_edge::partners_along_the_face_build_sound_against_the_germ`
- Before this PR those faces were re-pointed onto the kept record; now they keep their own. Neither the README nor the PR body mentions the change.
- It may well be the right outcome, but it is an unstated behaviour change on the P0 path.

**m3. The glue refusal is member-order dependent, and its text is false there.** (sure, executed)
- Probe `a_staircase_across_a_filled_notch_prints_its_end`: lands at 0 / −0.75ε / −1.5ε.
- "U then fill" refuses `BooleanError::ClassUnheld` InBand (margin 1.5ε). "Fill then U" builds. Under mutant `glue_keeps_either`, both build.
- The doc at `ops.rs:6963-6966` says the glue offers only the census's kept record, so this is by design. But the printed text is "no record they wear holds every cell the act moves" — here the moved face's own record does hold every cell.
- The recourse does not mention member order.

**m4. Planar faces with curved edges are sampled, not bounded.** (sure, executed)
- `worst_cell` reads vertices plus `CERT_SAMPLES` interior samples (`crates/topo/src/one_record.rs:439`).
- `a_planar_face_with_an_arc_edge_is_read_at_its_samples`: the class holds while a rim point stands 1.015ε off the kept plane.
- Small (about 1.5% here, more for a full circle between samples), but it is an under-read on the "holds" side and the README is silent on it.

**m5. Doc says "first-written"; the merge passes arena order.** (sure, inspected)
- `[topo.one-record.kept]` at `crates/topo/README.md:2113` and the `mint` doc at `one_record.rs:473` say "first-written of those that hold".
- The merge passes the run in arena order, and `merge_faces.rs:92, 1893, 2514` say "arena-first". The PR deletes the sentence that distinguished the two.

**m6. The PR body's "untracked" for the red rows is partly wrong.** (sure)
- `face_normal::tests::no_source_file_folds_the_bit_by_hand` is red on the base tree (executed) with hits in `battery.rs`, `injective.rs`, `offset_axial.rs`.
- The first two are tracked: `work/scalar/main-red-two-hand-folds-of-the-sense-bit-in-battery-and-injective.md` and `work/green/main-red-three-source-census-rows-trail-main-at-5f7f0ff4c.md`.
- The `offset_axial.rs` hit looks untracked, and the PR filed nothing for it.
- The fan-mev row and the square-search row both fail on the head in my runs and match open `work/green` rows by failure text. I did not execute either on base; the PR does not touch their code (inspected). The square-search failure is seed-dependent (4 of 7 full lib runs).

## NOTE

- **Claim 1 holds.** (inspected) `OneRecord::retiring` and `Retired::new` are private. The four minters (`run_token`, `one_record_across`, `of_result`, test-only `merge_coplanar_faces_glued`) all go through `mint`. Other re-chart doors mint no token.
- **Claim 2 holds.** (inspected, partly executed) Corners cover all loops including lone ring vertices; the facing turn is correct; a 1.6ε description-only gap refuses InBand in both facings.
- **Refusal texts are clean.** (executed) None says "kernel defect" or "no valid body"; all say "the input's geometry is to blame" with the tighten-ε recourse.
- **Unread text is misleading.** (executed) Plane against cylinder prints "a Cylinder description has no bound over a face's region". The kind named is the kept record's, and Unread conflates two-kinds, no-bound-kind and unreadable-ball (`one_record.rs:278`). The Unread standing is Limit, yet the recourse offers "tighten ε".
- **Worn-outside rule is vacuous in two callers.** (inspected) `worn_outside: false` is hard-coded in the Boolean glue (`ops.rs:7031, 7039`) and the test stand-in (`merge_faces.rs:2085`).
- **Cylinder tilt bound is loose but sound.** (executed) It first refuses at 0.7ε tilt where true displacement is about 0.35ε. Same bound as the face-pair door. I find the two looser bounds (sphere without a ball, torus whole-surface) acceptable.
- **A revolve's closing merge could panic on `ClassUnheld`.** (unsure, inspected) `crates/sweep/src/revolve/partial.rs:323` maps any other merge refusal to `unreachable!`. I did not construct a multi-record run there.
- **"Input to blame" may mislabel a kernel fault.** (unsure, inspected) If the glue verdict is Zero yet a cell is definite because the kernel moved it, the text still blames the input.
- **A bump wall cannot reach the Boolean.** (executed) `finished` refuses it (`MergeableFacesAtRest`), so operands cannot carry such classes at rest.
- **Measurement re-run.** (executed) The 35 sweep closure rows pass at head at default ε, 1e-6 and 1e-12. The PR-row slice (94 lib + 111 integration) passes at all three. The pre-arm CI commit `0e56a004fe` had exactly 38 closure failures, matching the PR body.
- **DESIGN.md hunks** are identical to the 8544 branch's. (executed diff)
- **One more red row at my baseline, cause not established.** `review_cleave_nurbs_lane::a_disjoint_union_with_the_m7_8_cube_grafts_its_carriers` (slow set) fails with and without my switches, in `finish`, which the PR does not touch. Likely my opt-level-1 build; I did not check it against base.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q8.

- **Q1 — a second "does this record hold" beside the face-pair door's: yes, several.** (sure, inspected)
  - `one_record.rs` `worst_cell` / `class_cell_on_record` (~360-440) reads cells on the kept plane.
  - `attach.rs:721` `edge_on_plane` reads the same thing (ends, then CERT samples), but typed as a kernel defect.
  - The tier-3 planar residual and step-import's own `one_record` / `round_gap` do it again.
  - The plane arm in `one_record.rs` is hand-written beside `plane_pair_bound`.
  - `displacement_over` special-cases the torus beside `reading`.
  - The filed P3 band-edge row is already a disagreement between two of these.
- **A fix that reproduces the defect it closes: partly.** (m2 and m4 executed)
  - The P0 was "moves cells it never re-reads".
  - m4 leaves the curved-edge interior of planar faces read only at samples.
  - m2 leaves a path where moved faces get no reading and no refusal.
  - M1 is the same shape at the process level: a census row the change never re-ran.
- **Q4 / Q5** — "first-written" against arena-first (m5); the refusal text is false in the glue (m3); README is silent on m2 and m4.
- **Q2 / Q3 / Q6** — `mint` is the one door and refusals are typed. The `Unread` variant carries three causes under one name. Nothing else to report.
- **Q8** — I read `one_record.rs` end to end. It is not the largest file the diff touches; `ops.rs` and `merge_faces.rs` I read only around the hunks and call sites.

## Dispatcher corrections

- The brief's "three red rows, confirm on base" should be four on the head. The fourth (M1) is this PR's and green on base.
- Slow-set selection on CI missed a scanner row even though the PR edits `ops.rs`, a file that row scans.
