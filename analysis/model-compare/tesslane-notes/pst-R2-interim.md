REVIEWER (PR 8033, head ffec9dcd47) — INTERIM. Verdict so far: APPROVE-WITH-FIXES leaning, gated on the MAJOR already sent (the unit's own `chords::tests::a_sphere_arm_row_of_a_spline_carrier_is_admitted_and_a_lines_refuses` is red at ε 1e-12 on hosted CI). No unsoundness found in the bound.

Survived the outage: the detached checkout, my two probe files, the base worktree and its complete fast-set digest (476 passed), mutants M1–M3. Redone: M4 (it was left applied in speed.rs; restored from my copy and re-run) and M5–M8.

Held so far
- C1 (bound sound): my own probe in `geom-brep` (degrees 1–5, 2–65 controls, rational weights 0.1–10, interior knots up to multiplicity p, three scales, six charts incl. both cone nappes and the plane; spans: whole, drawn, knot-to-knot, zero width on a knot / at a domain end / inside a span, 1e-9-wide at a knot) against the chart map's own derivative from `eval`/`deriv`: 50,412 answered asks, 0 under the true speed (least bound/true 1.0014); reversed → NotASpan, past domain → OutsideDomain. Controls are the chart-frame net (`framed_net`), weights are positive by the net's constructor.
- C2: per-span pieces are a fixed `halving_count` per nonempty span in span order (`geom_core::spline::speed_pieces`); probe asserted spans tile the domain in order, window width p+1, span sup ≤ whole sup, sampled |C′| ≤ span sup, point in its window's box. Never fired.
- C4: the three new `unreachable!` are guarded by the one `match` beside them; a pole end is minted only for (Conic, Sphere) (`projected.rs:1783`, the other constructor writes `pole: None`). By inspection.
- C3 argument: one production reader (`chords.rs:640`); differential still running.
- C12: `work.py lint` ok; registry == umbrella `blocked_on` by hand.

Findings so far
- MAJOR (sent): unit's own fast row red at ε 1e-12.
- MINOR, DEMONSTRATED (mutants; the three new `speed_net_rows` rows stay GREEN under 5 of my 8): window one control off, either way (caught only by the older `speed_rows::a_projected_images_bound_dominates_it_on_every_chart`); open overlap in place of closed; span chunks paired in reverse (the search row's doc says it breaks on "a span's speed off another span"; it does not); a cylinder/cone v-axis read off the first stretch only. The PR's two mutants do red as stated (whole box: ring row; one span: both).
- MINOR, DEMONSTRATED: the search row is vacuous under refusal. Under the whole-box mutant it answered 0 of 96 and PASSED; unmutated it answers 40 of 96 (56 `ThroughSingularSet` accepted silently, no floor on answered draws). 8 nets, cubic non-rational uniform rings only.
- MINOR (C7), measured: one ask costs 165 ms on a 2,937-control net whatever the span (10 ms at 184, 620 ms at 11,748: linear in controls; `map_scalar` + all spans' pieces rebuilt per ask, no memo). Per-face count on a real body still to measure.
- C14: hosted, merge ref 6f7a16e393: kernel job's 5 FAILs are all on the list of main's reds (topo ruled_region ×3 ε, geom-brep ruling at 1e-12, sweep prism-corner at 1e-12); tools = baseline_census; sym = sym11; demos = impeller only; app job = the MAJOR row, then cancelled at 6 h in `a_loops_edges_read_simple_knots_at_every_scale`; mesh budget meter cancelled at 6 h. The unit's slow mesh rows all passed on hosted. The tour's `every_teapot_wall_is_attempted_by_the_suite` is in the tour's slow set and did NOT run on hosted.
- NOTE: `a-projected-splines-azimuth-bound-reads-the-whole-carrier-speed` is titled "up to 1.6x" and its own body gives 1.27 against 0.16 (7.9x) on the teapot's torus azimuth.

Still to run: head fast-set digest against base; my bodies (loops round each chart's axis, donut inner side, scales, coarse δ) on a tree with PR 8040's fix applied to both sides where compared; cost per face; ε 1e-12 reproduction of the MAJOR; the tour's teapot check if it fits.
