
**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR, fixable; the rest are MINOR, NOTE and style.

**Claims**
1. One route: HELD. Grep: no `Lane::Curved|Walked`, `loop_polygon`, `pole_columns`, `Rectangle` route, `chart_table::ruled`, `Reads::Iso`, `with_curved|with_trimmed` or `tessellate_curved` is left in the tree. Second statements: the lattice and the winding read are once. A loop's place has one source, but the walk's apex decision is now read twice (Style S1).
2. Two emitters: HELD on probe. `walkable` reads the surface kind (cylinder or cone) and the lift's `coordinate_line`, not edge carriers. Every walked body in the probe has the same count on base and head. A walked face skips `singular_row_shape` (trimmed.rs:626 returns before :634). That is safe only because finish refuses a cone face crossing its apex mid-edge (`ChartSingularityNotAVertex`, lift_probes.rs:1399) (S6).
3. Acceptance, counts: FALSIFIED (MAJOR M1). Instrument: corrected (MINOR m1). Re-derived counts: all four d9 torus bands fit 2·nu·rows + c, with rows 3→2 (340=2·56·3+4 → 228=2·56·2+4; 618/414, nu 102; 353/237; 203/137). The named cause is consistent.
4. Acceptance, no refusal: HELD over 1,014 probe rows. Only differences between base and head are M1's six rows; 5 Triangulation refusals (a ring frustum's sliver top) are identical on base.
5. Promises on moved faces: HELD on the probe. 1,003 meshes pass check_mesh and check_winding, and the worst sampled deviation is 1.000·δ (0 over). Admesh not run.
6. Refusals: HELD. The six variants are gone from the enum, pncad-py's tags and stubs, and every non-history file. Only `docs/dual-review-log/rows/PR-6430.md` names one. No refusal became a silent mesh in the probe. One lost property: m4.
7. Chart table: HELD by mutant. Floor off reds `the_football_revolves::a_thin_lemon_meshes_closed_wound_and_within_delta` and `…_drawn_as_two_arcs…`. The zero-speed guard off reds `review_m2_pr6_errors::survives_denormal_delta_typed_overflow_on_curved_bodies` (`ResolutionOverflow{count: NaN}`). Dust speed with an underflowed h still refuses `ResolutionOverflow`, so it is sound. Domain read before chords: no probe face refused for it. The pole guard is "stated once" by the table only by citation; its code is `trimmed::repeat_columns` (S3).
8. Moved rows: mostly HELD. d9 and route_rows digests are regenerable goldens. The table's `cbf29ce484222325` is FNV's empty stream, matching "records an empty stream". Lost rows: m2 and S7.
9. Time: HELD on a sample (release, quiet, ×2). `winding_rows::the_whole_frustum…` 20.7/19.7 s → 0.76/0.59 s. My revolve-meshing probe 8.1/8.3 s → 9.5/9.1 s (+10–15%), consistent with the PR's per-face ratios. Tour not re-taken. Its nextest.toml slow-set note still says 6.23 s (S12).
10. Docs: mostly HELD. The `[mesh.sizing]` bullet is the item's sentence, and lib.rs and the module docs describe one lane. Stale sentences: S4, S5, m3.
11. Sweep: extended; hits in S4 and S5.
12. on_their_rows: CORRECTED (MINOR m5).
13. Ported rows: the 5 ports pin watertight and volume for split, placed and band. Lost: m2 and S7.
14. Gates: HELD. The walk.rs and trimmed.rs debug-only subjects remain with live counts; the copysign and bare-rounding tables follow. CI's 3 kernel reds name sites this diff does not touch (intersect.rs, ruling.rs, arms.rs, ops_gate_finding_set_rows.rs); walk.rs is absent from both sides of the assertion. Attribution HELD by reading the annotations.
15. Refused bodies: HELD on a sample. I ran mesh7r1's seamed body: tier 1 Ok, tier 3 `ScaffoldingStrutVertex`. The list matches the census at δ. At 2δ the strutted cap meshed on base (22 triangles, ok/no/no) and refuses now; the PR says only "was Triangulation" (NOTE).
16. M1's class.

**Findings**
- **M1 MAJOR, DEMONSTRATED**. Ball r=1 minus box y≥0 at δ 3, 1, 0.3: sphere face 26 → 40 triangles; one lattice row → two at y −0.866/−0.5; base within δ. Cause: chart_table.rs:479 `ceil_count(v1 - v0, hv)` on a window of 1.5707963267948968 (rim at v = asin(2.8e-16)), ÷ π/4 = 2.0000000000000004 → 3. This is the PR's own torus-band cause on the chart lane, so "No face is greater anywhere" is false. The same exposure exists for `nu` at trimmed.rs:661 (likely, unprobed).
- **m1 MINOR, DEMONSTRATED.** compare.py counts base keys only. Base `final-mesh`: 37 base faces have no after row and are absent from the table; 18 are curved-lane faces, among them d9 body b4761dc6d792 at δ 0.15 (one meshed at 4 triangles, one `UnsupportedCurvedDomain`) and patch_memo's 12. 130 after-only faces (a_cut_sphere_wedge 24 sphere, route_rows, probe_review, the strutted cap) are never compared. The README dates `final-*` at 4feb5ab852; the PR says 539a86a0d0.
- **m2 MINOR, BY-INSPECTION (grep).** `walk::overused_identified_edge_in` (walk.rs:79-91) says "a row pins that, since `n > 3` is a mutant". That row was `curved::tests::three_uses_of_an_identified_edge_is_already_the_defect` and it retired with curved.rs. Nothing in src or tests calls the census but trimmed.rs:1177's debug assert, so `> 2 → > 3` survives every row.
- **m3 MINOR, BY-INSPECTION.** topo `pcurves/lift_agreement_rows.rs:237` still says "The pinned exception is `mesh::walk`'s `unwrap_tie`, the curved lane's…". The unit deleted that entry from LISTED in the same file.
- **m4 MINOR, BY-INSPECTION.** errors.rs' retired `the_meridian_free_refusal_prescribes_a_seam_only_where_one_exists` pinned that a refusal does not send a caller to a seam or pole that does not exist. The one-rim cylinder face now refuses `OuterOpen`, whose text (types.rs:520-526) says "seam the face so the loop closes". It also names "the trimmed lane".
- **m5 MINOR, DEMONSTRATED (mutant).** With `on_their_rows` a no-op, only step-import `poleguard::the_halfcap_eps7_witness_is_band_shaped` reds, and only at CAD_TOLERANCE_EPS=1e-6. It stays green at default and 1e-12, every football and needle row stays green at all three ε, and the full mesh suite stays green at default. The needle's `TrimLoopOrientation` was a defect of on_their_rows' first draft (b355da0577, fixed by 1e0a739211's period-aware copy), not a pre-existing cause. So the PR's "it fixes … the football horn's cusp read at −π" is wrong, and the function has no row on the per-PR (default-ε) gate.

**Spec deviations**
- Reported: on_their_rows, outside the item. It is justified for the ε 1e-6 half cap, and its account is corrected in m5. Unminted witnesses mint first. Frames are not rendered.
- SILENT: M1. The chart table states the pole guard only by pointing at trimmed (S3). The walk's apex decision is a second read (S1).

**Rubric**
- Idiom and structure: 3. Clean retirement, but the dispatch is five types (`Lane`, `Route`, `Routed`, `FaceRoute`, `Routes`) for a two-way choice, plus a one-line `read_domain` wrapper. An `unreachable!` rests on two reads agreeing.
- Test quality: 3. The floor and the zero-speed guard are pinned; the walk/lattice choice is pinned by counts. on_their_rows has no default-ε row, the census threshold lost its row, and no row looks at a coarse δ on a boolean-cut hemisphere.
- Doc and comment honesty: 3. The main docs are rewritten well, but stale prose remains (S4, S5, m3) and the PR body's census claims overreach (M1, m1, m5).

## Style
- S1 (Q1) trimmed.rs:453-497 against :2589 and :3820-3840: `walkable` decides the apex again through `topo::readback::vertex_point` plus `at_a_pole`, after `face_polygon` has already computed `singular` through the chord-end positions plus `is_singular`. `walk_face` then `unreachable!`s if the two disagree, and its comment argues they are one function. `singular` is in hand at the call (:626). `straight_rows` (by EdgeKey) and `walkable`'s per-row `straight_row` loop are likewise two passes over one classification. A second statement minted by a unit that removes them. sure
- S2 (Q1) "trimmed lane" 55× against "chart lane" 44× in crates/mesh/src and the README, plus `Lane::Trimmed` and `mod trimmed`. Two names for the one lane, including in new text (types.rs:523 refusal text; the gate subject "the trimmed lane call"). sure
- S3 (Q5) chart_table.rs module doc lists "the pole guard" among what the table states once, but it lives in `trimmed::repeat_columns`. The floor's predicate (`on_one_meridian`, trimmed.rs:530) also lives outside the table and is passed in as a bool. likely
- S4 (Q4) sizing.rs:727-729 says "the chord pass sizes an edge before any face's walk has established its window". This unit makes the route read every domain before the chord pass, so the premise the φ-window argument cites has changed. likely
- S5 (Q4, the disclosed blind spot) prose that still describes the retired walk in present tense: mesh8r1_probes.rs:1-9 ("that body no longer reaches the walk… the branch door refuses it"; no door is asked now); mesh7r1_probes.rs:10-20; r2_mesh7_probes.rs:17; placed_balls.rs:1-4 ("`mesh::walk`'s band columns"); all.rs:215. Class: look in every tests/*probes*.rs header. sure
- S6 (Q5) `walkable`'s doc (trimmed.rs:448-450) says a face whose sides pass through the apex onto the other nappe takes the lattice. With no apex vertex the code walks it (2 runs, apexes 0), unguarded by `singular_row_shape`. It holds only through finish's `ChartSingularityNotAVertex`, which the doc does not cite. unsure
- S7 (Q3) the_one_face_ball.rs:199-208 still says the ball face beside the slit "meshes as the sphere cut by the slit". The row that measured that (curved::tests::the_ball_face_beside_a_slit_meshes_as_the_whole_sphere, which checked volume) retired, and `tessellate` now refuses the body at the slit face, so nothing observes it. likely
- S8 (Q7) tessellate.rs:298-304: `read_domain` is a doc-carrying one-line forward to `trimmed::face_domain`. likely
- S9 (Q5) topo props.rs:6368 now says "Public for the consumers across the crate boundary that hand a loop to geom_brep::props' doors". The only such consumers left are tests, and the filed stranded-API item does not list `loop_edges`. likely
- S10 (Q5) lib.rs: `pub mod walk` exports nothing public. Possibly pre-existing. unsure
- S11 (Q6) the census's `final` commit id differs between the README and the PR body; the data is deleted before merge, so the evidence has no stable reference. likely
- S12 nextest.toml:213 still records 6.23 s for `the_whole_frustum…`, which now runs in 0.6 s. Possibly not the unit's line. unsure
- Class note for M1: every `ceil_count(window, step)` over a window read off stored rows (chart_table.rs:466, :479; trimmed.rs:661) ceils rounding dust. Sweep them together.
- Questions exercised: Q1, Q2 (grep-level), Q3, Q4, Q5, Q6, Q7. Q8 only partly: trimmed.rs lines 1-140, 440-850, 1270-1300, 2470-2790 and 3790-3890 read; not end to end.

**Executed:**
- Builds of the merge-base a567e859fd and the head, release.
- A 1,014-row differential probe (revolves and booleans, δ 3…1e-3) on both, and a hemisphere diagnostic on both.
- Python re-check of the ceil.
- compare.py run, plus my own one-sided-row join over base-mesh/final-mesh.
- Mutants (env-gated, reverted): on_their_rows off, the floor off and the zero-speed guard off, over the full mesh suite and over sweep football plus step-import poleguard at ε default, 1e-6 and 1e-12.
- mesh7r1 tiers via its own row.
- Timing, ×2 per side.
- CI annotations via gh api.

**Read only:** the diff of src, README, gates, pncad-py, and the tests named above. Not run: admesh, the tour, the full sweep suite, any render.

The worktree is removed and the checkout is clean. I glimpsed no other review's work. Unattached probe source available on request (I deleted the scratch copy from the checkout; the original is at /tmp/claude-0/s/589026795789/scratchpad/zz_review_probe.rs).
