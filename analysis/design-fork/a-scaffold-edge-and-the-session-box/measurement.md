# Null joint: what the placeholder circle carries (ONEROUND measurement)

Probes: `crates/geom-brep/src/null_probe.rs` (placeholder recognised by value; `#[track_caller]` logs on 16 `EdgeCurve` getters), `crates/topo/src/null_probe.rs` (a log line after each production mint), the site-row outcome in `pcurves/site.rs`. Runner `run.sh` (`cargo nextest run -p <pkg> --profile ci`, `NULLPROBE_DIR` set); summaries in `m2-table.txt`, `m3-siterows.txt`, `m4-endpoint-pin.txt`. All suites green except one row (§Off).

## M1. The sites
- READ: 8 production mints: `revolve/full.rs` ×3, `blend/surgery.rs` ×2, `fuse.rs` ×1 (one spec, two arms: `mekr` loops and `mef` chord), `euler.rs` `NewCurve::spec`'s `Chord` arm. Test-only (whole module under `#[cfg(test)]`): `splitting/reassembly.rs`, `seqgen.rs` ×2, `fixtures.rs`, `review_d18.rs`, `review_m1_pr4.rs`, the `containment.rs` test (its line-1364 hit is a comment above the circle reader, M3c). The constructor's own test and 3 more files call it too (M5).
- READ revolve: `build_lamina` (`mekr` on `qs[0]`), `zip_seam` (`mef` per chain vertex), `build_turn_lamina` (`mekr`); the public full revolve only. Each edge is killed on the next line by `kev_describing(he_plus, &[])`, which merges the copied vertex into the original. It never leaves the function.
- READ fuse: called by `boolean/zip.rs` `fuse_by_joint` (the boolean's zips; `slit.rs` partings call it as well) and `splitting/section_cones.rs` (the split's pinch cones). It is killed in `fuse` itself by `kev_describing(he, &[])`.
- READ blend: both are in the annulus-band surgery: `mef_trim` where a support's two feet are one vertex, and `lone_host_trim` (`MefSite::Lone`). Both are re-described later in that surgery: `described` → `attach_contact` → `set_edge_curve` (`surgery.rs` ~6489) on the trimline's real circle `arcs[i].host_curve`/`mate_curve`.
- MEASURED Chord sugar (`Construct::mef_chord`/`mekr_chord` at one vertex). topo: all 526 mints come from tests calling the door directly. sweep, mesh, verbs, pncad: 0. step-import: 437 mints from `assemble.rs` phase A, re-described in phase C (`adopt.rs` `set_edge_curve`). editor-core: 7. `chord_join`'s lone-site path (`chord_spec` returns `None` → `mef_chord`) is never reached by a `ci` set.
- READ none can leave a finished op. Tier 2 refuses `ScaffoldAtRest` (`validate.rs` ~8243).

## M2. Are the joined points one point, bit for bit? (MEASURED)
Sets: `ci` profile of topo and sweep at default ε, 1e-6 and 1e-12; mesh, editor-core, verbs, step-import and pncad at default ε. Totals over all rows (mints / two-vertex / two-vertex not bitwise / largest distance):
- `fuse.rs` loops-`mekr`: 12886 / 12886 / 54 / 1.0ε. `fuse.rs` chord-`mef`: 40346 / 40346 / 138 / 1.0ε.
- `revolve` lamina 2423, zip_seam 10735, turn_lamina 34: all two-vertex, **0 not bitwise**.
- blend trim-chord 1444 and annulus-lone 958: **one vertex every time**.
- Chord sugar: 2028 mints, one vertex. Test-only reassembly zip: 174 two-vertex, 0 not bitwise.
- 202 mints across the rows run at a scalar with no bit channel (dual or symbolic); they are counted as not compared.
- **Revolve and blend: zero non-bitwise cases. Fuse (Boolean, split pinch) has them**, by test (largest distance):
  - ε-scaled fixtures: `glued_pair_rows::a_fold_step_glues_a_pair_its_door_reads_in_band_today` 0.4ε (topo, every ε); `a_cone_apex_on_an_edge::an_edge_ending_just_off_the_apex_refuses_box_first_and_builds_cone_first` 0.3ε (sweep, every ε); **`g_family_review_rows::a_far_near_tangent_row_builds_one_body_or_three` 0.99999ε** (editor-core; also 0.001ε pairs).
  - ULP-scale (constant in metres, ≈1e-16–9e-16 m, so 1e-7 to 9e-7 ε at default ε and 1e-4 at 1e-12): `a_doubled_line_does_not_revert::a_pinch_of_unequal_bricks…`, `a_keel_on_a_bores_ruling::{the_keel_as_one_edge…, the_slit_form…}`, `a_slit_tip_on_a_curved_face_reads_its_full_turn::` ×4, `a_closed_conic_in_the_partners_face::a_puck_and_its_rounding_ring_unite`, `mate7a_torus_rest::the_g1_tube_chain_is_one_bent_tube`, `pi_seam_and_kiss_through_the_boolean::` ×3, `r1_probes_m9_3::probe_peg_offset_one_ulp_characterized`, `reach_aligned_half_rods::` ×2, `names::emit_topo::a_pairs_flush_line::a_crossing_of_two_flush_edges…`, `union_pinch_member_order::a_slab_holding_the_contact_refuses_to_be_cut`.
- Also measured: the circle's END evaluation is not bitwise `p` in most mints. At default ε it is ≈2.2e-16–7.8e-16 m off. The start is bitwise `p` in 75–87% of mints, depending on the row; the rest are about 1 ULP off.
- Tour (`demos/tour`, `--cargo-profile ci-tour --profile ci`, 99 passed): revolve 2083, fuse 10580, blend 2726 and Chord sugar 48 mints; **0 not bitwise**. The fuse count includes 57 no-bit-scalar mints. Site rows there: blend 2208 and fuse 3 `clear-walk-failed`.

## M3. Who reads the placeholder's geometry between its mint and its end
- (a) READ, inside every mint (not instrumented: these read the spec before an `EdgeCurve` exists). `certify_edge_spec` runs `wedge_reach` on `spec.carrier` against both faces, and the reach bounds it gets feed certification. `run_checks` checks the endpoint pins (M4), check 2's whole-turn verdict, and the Scaffold `RevolvedPoint` residual at `CERT_SAMPLES`.
- (a) MEASURED, site rows. In faces whose chart mints rows, `pcurves/site.rs` `site_rows` reads the new edge's carrier and interval (`traversal`, the `on_a_pole` end tests) and walks a chart image of the circle in that face's chart.
  - Outcomes, sweep@1e-12 and the five other crates: blend trim-chord 948 and fuse 129 end `clear-walk-failed` (`SiteRows::Clear`), which **drops the rows of every half on that face's walked loops**. Blend annulus-lone mints never walk (0 records).
  - Fuse loops-`mekr` **minted certified chart images onto the placeholder's own halves 10 times** (`reach_aligned_half_rods` ×2, `a_knife_edge_fillet…::the_valley_through_the_boolean_fills_in_either_order`, `curved_coincident_fates::a_slanted_rod_and_a_coaxial_rod_are_cut_alike_in_either_order`).
  - In those 3 tests the kill then reads the circle again: `euler_kill.rs` ~827 `kev_describing` → `pcurves::turn_element` **decides each killed half's turn through the circle**.
  - No faces, covers, census or winding read it in any production window. Other reads: `attach.rs` ~2242, where `Named::of` lists the surface keys a curve names during an orphan scan (no geometry).
- (b) MEASURED blend. Between the `mef` and `set_edge_curve` there are no reads beyond the mint's own site rows. At the re-description itself, `set_edge_curve` reads the old curve's description names (`attach.rs` ~689) and its locus certificate (`euler.rs` ~3796); nothing geometric is decided. READ: the real closed trim circle is in hand at the mint. `mef_trim` receives `curve = &arcs[i].host_curve` and discards it for the placeholder when `v1 == v2`. `lone_host_trim` is not passed it, but its caller holds `arcs[0].host_curve`.
- (c) READ, the recognisers:
  - `chord_join::lone_site_placeholder` (`start == end && is_scaffold`): `splitting/join.rs` ~1140 skips it in the section's area sum (a loop of placeholders alone is a point), and `section_loops.rs` ~146 returns no `u_ref`.
  - The circle arm in `splitting/containment.rs` ~1362: a whole-turn scaffold refuses `corrupt()`, a short one reads as a conic, and an in-band one escalates.
  - `fate::along_spec`: a closed kept edge, the whole-turn scaffold included, is copied as the chord's spec in the dropped face's chart; it does not recognise the placeholder.
  - `chord_join::closed_edge_spec`: copies any closed circle or ellipse edge whole; it does not recognise the placeholder.
  - `validate.rs` ~8243 `ScaffoldAtRest` (any scaffold). `sweep/src/swept.rs` ~1631 re-describes a cap's scaffold rims.
  - None tells the placeholder from an honest whole-turn scaffold (as `lone_site_placeholder`'s docs say).

## M4. The "bitwise" claim (MEASURED, `m4-endpoint-pin.txt`; `EdgeCurve::certify`, the door `mekr`/`mef` reach through `certify_edge_spec`)
- Endpoint pin = `check_residual` on `|c(t0)−start|` and `|c(t1)−end|` against the band: **a band read**.
  - With the pair p and p+fε along x, y or z, f ∈ {0.1, 0.5, 0.9} certifies, f ∈ {1.1, 2, 5} escalates and f = 20 refuses `ResidualExceeded`, at three anchors, with either end displaced.
  - The circle's start is bitwise p at all three anchors. Its end is bitwise p at one (123.456, −789.01, 31.4159) and 2.2e-16 m off at the other two.
  - The docs of `zip.rs`, `fuse.rs` and the constructor that say the pin "requires" bitwise coincidence are false; M2 shows non-bitwise pairs up to 0.99999ε certified and zipped.
- READ `kev_describing` after: `kev_merge_moves` is true for any killed edge with a `Certified` carrier, so every merged-fan edge not listed is re-certified at the survivor's point (`certify_rebased_run` → `recertify`: every check, band read). Listed ones are certified from their new spec. **For a `NullScaffold` killed edge `kev_merge_moves` is false and no fan edge is re-certified**: the merge assumes the two vertices hold one point (`euler_kill.rs` ~1041 docs).

## M5. The rows
- READ test references to the constructor (excluding this probe): topo 21 (`euler.rs` tests 8, `euler_kill.rs` tests 3, `containment.rs`, `review_d18.rs`, `seqgen.rs`, `fixtures.rs`, `review_m1_pr4.rs`, `reassembly.rs`, `tests/` 4), sweep `tests/` 3, geom-brep 4. More tests mint it through the Chord sugar without naming it.
- MEASURED readers of a point on the circle:
  - `split::tests::split_self_loop_edge`, which asserts the π split lands at p+2x̂ (it passes).
  - The `split.rs` ~316 `split_specs` reads in `seqgen` and `review_m1_pr4` sequences.
  - `euler_site_pcurve_rows` / `test_support_fixtures.rs` rows, the circle carrier read through rows.
  - `pcurves::lift_agreement_rows::a_split_at_the_pole_decides_its_childrens_turn` and `pole_slit_tests::a_one_edge_loops_split_closes_on_its_children`.
  - `review_m2_pr3.rs` ~939 restating it in a chart.
  - The constructor and endpoint tests in `geom-brep` (`survives_full_period_mapped_and_endpoint_pinning`, `d2_*` at `certify.rs` ~7888).

## M6. The slab
- READ: centre p+x̂, radius 1, axis ẑ, u = −x̂, so v = −ŷ. The circle spans x ∈ [p.x, p.x+2], y ∈ [p.y−1, p.y+1], z = p.z. MEASURED: `split_self_loop_edge`'s π point at p+2x̂ passes.
- Session box |coord| ≤ 1000 m (`SESSION_BOX_EXTENT`). The circle leaves through the **+x face when p.x > 998** and the **±y faces when |p.y| > 999**; never through −x or ±z.

## Off the question
- MEASURED: `sweep` at `CAD_TOLERANCE_EPS=1e-12`, `self_intersection_proves_injectivity::a_flush_union_at_the_session_boxs_wall_holds` fails (`CrossingInsertion` … `Escalated` `carrier_endpoint_end`, interval scalar). Not placeholder-related; not re-run on an unprobed main. It would belong on the slate of the program that owns `topo/src/boolean`.
- The recognisers' blind spot (M3c) and the false "bitwise" docs (M4) would belong with the decision itself, on the ONEROUND slate.
- Instrument caveat: the default-ε topo and sweep rows ran with a looser recogniser that also matched honest unit-radius scaffold arcs. Their READ lists are not used here; M3 uses the 1e-12 and later rows, which ran with the exact-frame recogniser. MINT counts are logged at the call sites and are exact in every row. Backtraces stop at `k_stats` closures, so reads are attributed by `#[track_caller]` location and by the mint sites present in the same test.
