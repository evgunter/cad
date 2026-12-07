(angular-cap implementer) FINAL REPORT. Head 77cb6e9dda (base 57b0cbc157c + main 82fd0cc61e merged; your 84d87914e8d is an ancestor of 57b0cbc). Your eight queued messages arrived at 10:21Z; all acted on below. mergeable_state: unstable (no longer dirty).

THE FINAL STATE
- Value: `sizing::PIECES_PER_TURN = 8.0`, `MAX_ANGULAR_STEP = TAU·(N+1)/N²` (9π/32), derivation in its doc.
- One home: `sizing::turn_step(span, step)` = refuse NaN/sign-negative (ceil_count's first refusal), then `step.min(MAX_ANGULAR_STEP)`. `turn_count` = `ceil_count(span, turn_step(..)?)`. Readers: a face's lattice counts through `turn_count` (curved `grid_counts`, trimmed columns, `lattice_rows` sphere/torus/spindle, circle/ellipse/spiric carrier counts in `chords::carrier_count`); the chord schedule's sides take widths from `chords::FaceLattice::widths` → `turn_step` on axes `AnalyticRow::angular()` names (u always; v off the ruled charts; spline neither), which `Side::asked` hands main's `axis_count`; the cone's row step is `ρ_max · turn_step(u1−u0, hu)` (`chart_table::lattice_steps(width, hv)`). No angular flag in `Side`.
- (a) GATE: new `scripts/gates/angular-cap-one-home.sh` (grep-shaped, lib.sh's code view, test modules/comments/literals dropped, anchored exact-text skip for the two sanctioned lines: the const and `turn_step`'s `.min`). Passes the tree (875 files); `--selftest` OK; live mutation (`hu.min(crate::sizing::MAX_ANGULAR_STEP)` in trimmed) reds it. Blind spot in its header: the value without the name.
- (b) Evidence line appended to work/tesslane/chords-axis-count-and-sizings-ceil-count-are-two-spellings-of-one-count.md.
- (c) README sentence I would put: "It is applied once, in `sizing::turn_step`, the lesser of a theorem's step and the cap: a face's lattice counts an angular window through `sizing::turn_count`, the ceiling over that width, and a chord schedule's pieces take their width on an angle's axis from it; a step function returns its theorem's step and nothing else."
- Theorem steps only: sagitta 2·acos(1 − t/ρ) to a whole turn at t = 2ρ, +∞ past it; ellipse, spiric, sphere (both branches), torus/spindle uncapped. `cap_angular`, the torus capped-regime paragraphs and `torus_cap_regime_is_sagitta_capped` gone. "capped at π/4" prose re-worded everywhere a value pass finds it (src and two test comments; tools/tess-meter copies left, below).
- Unit row: `pr: 8686`, `branch: tesslane/angular-cap` set; lint ok.

ACCEPTANCE: pins `a_whole_eighth_of_a_turn_counts_alike_however_it_was_read`, `a_poisoned_step_refuses_through_the_angular_count` (red at π/4: quarter turn +1e-9 → Ok(3)). Fillet slit: no main door stores π/2 + 5 ulp (six builds probed); the read case reproduces and is pinned: `the_one_slit_band::a_revolved_bands_meridians_chord_to_its_rows`, `a_filleted_holes_one_slit_band_chords_its_slit_to_its_rows` (rows == meridian chords == 2; red at π/4: 3 rows vs 2 chords). Not marked closed (status is yours).

MOVED ROWS
- `reach_probes::a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice` [554, 420] → [554, 358], RE-PINNED, doc names the halves. Above (ρ_max 0.02, hu 0.635 finite, under both caps): unchanged. Below (ρ_max 2.0e-5, hu +∞): window π/2 + 1.3e-14 counted 3 at π/4 (knife edge), 2 now, repeat_columns → 3; rows at ρ_max·9π/32 instead of ·π/4 → fewer.
- D9 `every_corpus_body_meshes_to_its_committed_digest` + `..._at_one_and_four_threads`: filleted_hole_three_arcs δ 1e-3, 3e-4; filleted_hole_five_arcs δ 3e-3, 1e-3. Cause: the curved lane's rows over the band's quarter turn read long, 3 → 2, now equal to the slit's 2 chords (knife edge). HELD for unit 6.
- Nothing else measured to move (hosted: dependents default set run 47775883683 green; mesh+slow run 47779134523 only these; final head mesh run 47801185393 526/526). tools/tess-lint 93/93 local. Tour local: reds all main's topo refusals before meshing — lily lantern weld at 1e-6 (work/sectcone row), klein wall 3 at default and 1e-12 (raising site: `tests/klein.rs:139`, `Escalated { decision: PierceCurvature, predicate: bool_pierce_sector_side_curved }` at wall 3, SPLICE's). No [render] pushed: frames and the budget sheet are unmeasured.

CERT.RS: no bound holds to π/4 and fails to 9π/32 (exact distances; cone Dᵢⱼ any Δu; torus (★) integral remainder with window sups). `cone_scale`'s 32π coverage: 20 → 18 turns, prose fixed. WALK: needs under half a turn (Period::near), not the eighth.

WIDTH SWEEP (realized column/row/chord width → a count or another axis's step); pattern `/ n as f64`, `(u1 - u0) /`, `lever *`, `* hu|hv` over crates/mesh/src non-test:
- chart_table `lattice_steps` cone `lever * column`: now the asked width (turn_step), fixed.
- trimmed `lattice_candidates` realized `hu` → a node's clearance box: the lattice that exists, not a count; kept.
- chart_table `cell_metric` / curved `grid_counts` realized aspect → CDT metric: not a count; kept.
- nurbs_cert `BandCounts::aspect` realized → residual split `ceil_count` (1108): spline lane, not angular, by design ("the lattice that exists"); not this unit.
- sizing `sphere_grid_steps` aspect test reads theorem steps, no realized width; nurbs `hu = t·hv` theorem.
- chord schedule: piece floors read `FaceLattice::widths` (asked) and the carrier's count share `(b−a)·n/Δt` (a count, not a width); kept.
- `rows_at_steps`: not on this tree (unit 6's).
Blind spot: a width passed through a struct field under another name; read Node.step, Side.steps, BandCounts by hand.

ROUND-FRACTION SWEEP (earlier report) stands: filed work/tesslane/an-ellipse-pcurves-segment-count-is-a-ceiling-over-a-quarter-turn.md; tess-meter's three π/4 copies are a registered stale copy class (mesh5_probe doc), assertions don't read the kernel cap.

WHAT RESTS ON N: appended to work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md (dated). Reading: walk unwrap N≥3 (assumes); join foot (tests); repeat_columns (tests, search); pole_columns seam N≥3 and torus v-copies N≥3 (assume); sphere wrap strip ≥2 rows any N≥2 (floored); horn copysign cap < π (assumes); cert none; cone_scale rounding 8 turns at N=4. Running `mesh --profile ci`: N=6 — count pins only, plus one measured relation (`split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit`: bored ball at δ 3 encloses 1.105 of its volume, bound 1). N=4 — mesh not closed (chord segment an edge of one triangle) in 7 rows, e.g. `survives_washer_at_very_coarse_delta`; refusals `Triangulation{face}` (`survives_chordal_hunt_mirror_nappe_cones`) and `UnsupportedCurvedDomain` (`join::tests::every_lane_reads_the_pieces_of_its_split`). Causes not read past messages. N=8 in code.

ROWS FILED/EDITED: ellipse-pcurve issue (new); evidence on the-curved-lanes-triangles-beside-an-off-lattice-chord-point-have-no-containment-bound.md, chords-axis-count-...-two-spellings.md, how-few-pieces-a-turn-....md. lint ok.

HOSTED CI: PR draft → no gate on any head; probes as above. Timing: `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale` alone 706 s branch vs 602 s base (runs 47782739859, 47786714640); nextest.toml's 85 s note is stale on main; not filed. PR body follows.
