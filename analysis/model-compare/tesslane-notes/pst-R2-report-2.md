REVIEWER — FINAL REPORT, PR 8033 at ffec9dcd47 (part 2 of 2)

## Findings
- **M1 MAJOR, DEMONSTRATED.** `crates/mesh/src/chords.rs:948` `a_sphere_arm_row_of_a_spline_carrier_is_admitted_and_a_lines_refuses` fails at ε 1e-12 (hosted job 143500846099; here: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run --release -p mesh -E 'test(a_sphere_arm_row_of_a_spline_carrier)'` FAIL, PASS at 1e-9 and 1e-6). Its new line fixture stands 2.0e-10 off the cylinder, so the mint refuses at :987 before the row's assertion.
- **m1 MINOR, DEMONSTRATED.** `geom-brep/src/pcurve_cache/speed_net_rows.rs`: the three new rows stay green under 5 of 8 mutants: control window one off, down or up (only the older `speed_rows::a_projected_images_bound_dominates_it_on_every_chart` reds); open overlap for closed; span chunks paired in reverse in `nurbs.rs` (the search row's "*Breaks if* … a span's speed off another span" is not so); a cylinder/cone v axis read off the first stretch. Every fixture is a uniform non-rational cubic ring.
- **m2 MINOR, DEMONSTRATED.** `speed_net_rows::a_nets_bound_dominates_its_image_on_every_span` accepts `ThroughSingularSet` with no floor on answered draws: 40 of 96 answer unmutated, and under the whole-box mutant 0 of 96 answer and it PASSES.
- **m3 MINOR, DEMONSTRATED at the bound; no body built.** The textbook one-span rational quarter of a parallel on a unit sphere, at the equator and at latitude 45°, is minted by `geom_brep::chart_pcurve` and `speed_bound` answers `ThroughSingularSet` on (0,1) and on (0.4,0.6). On a sphere face `chords.rs:642` turns that into `SphereTrimShape { ThroughPole }` ("passes so near a chart pole"), for a circle on the equator; before this unit the same edge read `UnsupportedCurve`. The PR calls exactly this typing "false of the body" for the fitted loops it cures. The mint already certifies each piece's radial hull off the axis, so the refusal contradicts a fact the image holds. `step-import` mints `Curve3::Nurbs` edges (`entities.rs:1371`); I did not build such a body. The filed P3 row covers the missing bound, not the false type.
- **N1 NOTE, BY-INSPECTION.** `work/tesslane/a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed.md` is titled "up to 1.6x" and its body gives 1.27 against 0.16 (7.9x) and 6.49 against 3.53.
- **N2 NOTE, measured.** C7's cost: every ask rebuilds the whole net's pieces (`speed.rs` `net_stretches`, `map_scalar` + `span_speed_upper_bounds`), 165 ms at 2,937 controls, unfiled.
- **N3 NOTE.** A unit-pose body ×100 exhausts memory in the boolean (not this unit); for the dispatcher.

## Spec deviations
Reported by the PR: lever form alone (filed); the montage not shipped (filed); no body at the remaining refusal (filed); other ε not run. SILENT: none found, beyond M1 being the consequence of the last.

## Style
Exercised: Q1 (prose and constants greps, then by reading), Q2 (pattern grep, clean), Q3 (by mutants), Q4 (who cited the conic-only premise: tree-wide grep, the two ratified READMEs read at their clauses, no stale sentence left), Q5 (`speed.rs` header against the module), Q6, Q7, Q8 on `speed.rs` only, end to end; NOT on `pcurve_cache.rs` (14.6k lines), `chords.rs` or `nurbs.rs` whole.
- `speed_net_rows.rs:91` `sampled` is `speed_rows.rs:27` `sampled` token for token, and its `image()`/`charts()` re-spell `speed_rows.rs:560`/`:581` `projected()`/`projected_charts()`. A fresh copy in a sibling module. `sure`.
- `reach_probes.rs` `section_images_are_bounded_near_their_speed` is a third hand-rolled speed sampler (no angle wrap), beside a fourth older one at `trimmed.rs:5109`. `sure`.
- `nurbs.rs` `span_speed_upper_bounds` repeats `length_upper_bound`'s span/chunk pairing preamble line for line, including the `% != 0` guard that cannot fire. One of several readers of "pieces per span"; I would look at the `accel` twins too. `sure`.
- `spline_section_trims.rs:27` `ball` and `:24` `DELTAS` copy `quadric_pair_sections.rs:43` and `:184`; the reach row inlines the ball a third time. `sure`.
- `speed.rs` `net_levers` (the B-spline window's box) is a second, coarser reading of a piece's distance from the axis beside `projected.rs`'s per-piece `FrameBox`/`piece_controls` restriction the mint certifies with; m3 is where the two disagree. `likely`.
- `speed.rs:12–16` says the bounds take "two decisions … at `f64`"; the overlap filter (which spans an asked span meets) is a third, unlisted. `likely`.
- `speed.rs` `tube` closure: a lever selector that takes the chart only so one arm can match on it and `unreachable!` on the rest; `carrier_speed` and `Levers::of` still accept a `Net` they must never be given. Invariants by convention where the type could carry them. `likely`.
- `speed.rs` `net_stretches` returns `NetUnbounded` for an empty overlap, which a span inside the domain cannot produce under the closed filter; the name says something else. `unsure`.
- `mesh/src/types.rs:729` `ThroughPole` says "its closed-form azimuth speed bound"; a net's is not a closed form, and the sentence at `:1084` is what m3 makes false. Doc rotted while the code moved; `likely`.
- `chords.rs:945` doc line left unwrapped at 118 columns. `sure`.
- `speed_net_rows.rs` `RING_SLACK`: the measurement (1.03, 1.20 at 96) is at the claim site and the row guards it. Nothing owed. `sure`.
- Taste: the chord-pass unit row now carries two unrelated fixtures (a spline's admission, a line's refusal) under one name joined by "and"; M1 is the second killing the first. `likely`.

## Rubric
- Idiom/structure 4: one bound, one gate, the conic and line arms untouched; the per-span reading is the old rule on a smaller box. Marked down for the selector/`unreachable!` shape and the unmemoised whole-net rebuild.
- Test quality 2: the body rows are real contracts and passed on hosted, but the bound's own rows miss 5 of 8 mutants, the search can pass answering nothing, and one row is red at an ε row.
- Doc/comment honesty 4: the PR and tracker say what did not run and correct their own earlier premise; one false "*Breaks if*", one mistitled filing.

## Executed / read only
Executed: my `geom-brep` probe (soundness, span bounds, cost, edges); 8 mutants against `speed_net_rows`, `speed_rows` and the probe; `mesh` and `sweep` ci sets on both trees with digests; nine body probes of mine; the chords row at three ε; the quarter-parallel probe; the tour's teapot check; `work.py lint`; hosted job logs job by job. PR 8040's fix was NOT applied anywhere. Read only: the lever-vs-chart-map table (C8), the unit's slow mesh rows (hosted results taken, each run ID and conclusion read), `pcurve_cache.rs` beyond the touched lines.
After the outage: checkout, probes, base worktree, base `mesh` digests and mutants M1–M3 survived; redone: M4 (found left applied in `speed.rs`; restored from my copy) through M8, and everything after. The checkout is back at the bare frozen head; nothing committed, pushed or posted. A test worth keeping: the probe of claim 1 (random degree/knots/weights/charts, knot-ended and zero-width spans, truth from the chart map's derivative), cut to ~120 trials (40 s release, so slow set) or to 10 for the fast set; it alone reds all 8 mutants. I can send the source on request.
