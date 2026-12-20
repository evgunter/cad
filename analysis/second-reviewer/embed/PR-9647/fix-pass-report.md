fix-lap pass done. embed/section-edge-point head cd272fd0b6 (pushed). Nothing is running. Next I merge it into embed/section-edge-graph-at-join.

ITEMS
1 M1, one width: new `Lap {t, n, width}` (injective.rs, beside Pieces). `Pieces::lap` = at(t1) − at(t0), the pieces' own span enclosed from its ends. `Lap::place` = t + width·n, outward.
 - `Pieces::params`, `on`, `advance` derive from `lap_of(member)`.
 - `ChartCurve::lapped(Lap)` reads a closed form AT `lap.place()` (the same spelling as params), so the closed-form arm is back to the pieces' width. I found no reason it is wrong there: a closed form evaluates anywhere.
 - The deck-row arm reads `lap.t` moved by n deck shifts, only where the pieces' lap overlaps the row's own span width; any other width reads None (doc'd).
 - M1 rows taken in: `lap_review_rows::a_closed_form_read_through_its_join_reads_a_member_where_params_places_it` (unit circle, 64 vertex angles, both columns) and `…::a_run_read_as_one_graph_is_monotone_over_its_parameters` (through span and own span, 400 phases).
   On 44f4ac769d (that tree + these two rows, built locally) both are RED: "members read off their parameters: 480" and "161 runs read as one graph turn back inside their parameters". GREEN at head.
2 Run-level pins: the second reviewer's probes are taken in whole as `injective::lap_review_rows` (prints dropped, oracle via column_advance at params), plus a_members_parameters_enclose_its_place_outward and a_fitted_net_is_read_a_lap_on_as_a_general_one. Coverage:
 - prev and backward grow: turn_back (grown backward from a lap's first piece) and second_lap;
 - |n|>1, negative and two-channel decks: the fuzz, decks {−1,0,1}², n −3..=3;
 - the closed-form arm: closed_form_lapped plus the M1 rows;
 - Projected: the kernel row; Fitted: the new row.
3 params' enclosure: made what the doc says. Outward from at(t1) − at(t0), each step outward, so it holds t + n·(t1−t0). Pinned by a_members_parameters_enclose_its_place_outward (member 63 a lap back holds t0 on (0.1, 0.4333…), the ring's span, (−7.3, 2.9) and (0,1), and gapless).
4 Sliver downstream of `narrowed`: traced. No reader takes a rate over Curved.t for a Row: face_side_of → sliced (positions), Curved::psi is None for Row, tied_curve places by positions, and the other rate sites read their own parameters. Not fixed; FILED work/embed/a-run-starting-at-a-join-narrows-a-ulp-short-of-it-and-its-curved-t-takes-a-sliver-of-the-lap-before (P3), with the trace.
5 FILED work/pcert/net2-rate-box-over-a-one-ulp-stretch-is-wider-than-over-its-superset (P3), naming both callers. pcurve_cache/rate.rs is under no glob; PCERT's paths hold pcurve_cache.rs, the nearest charter.
6 The body row lands on the stacked unit: `sweep::all germ_sphere_torus_placements::the_rings_solid_is_embedded_through_its_sections_join` (slow set, 560 s), which reads the ring's deck-row lap members. Please say so in 9647's body.
7 Stuck-pair row: re-asked (unchanged at depth 0–2; refused in first_order before any presentation or graph, so neither PR reaches it). The CLASSIFICATION IS DROPPED. The premise (straight angles at 16v1/6v1/8v1) is not measured; the row states both outcomes and that measuring the tangents is the next step.
8 Ring row: the three dated sections are rewritten as one present-tense "The ring at its section's join", citing by name. "Wide, [−10.9, 19.9]" replaces "unbounded".
9 Docs:
 - `lapped` states the invariant (t in the base span, the lap is the span's width, why it is reduced's reading without the neighbour sliver, why dropping it is sound at a kink).
 - `Run` says what holds (image and rate on the piece; params is an outward enclosure that may reach a rounding and is read only as ordering or span).
 - `reaches_end` is reworded; its lap test stays, with one line why (a closed edge read through its join whose run stops at a vertex).
 - Row (a) (shape-pinning) is DELETED, superseded by the fuzz row, which pins the contract (image and rate hold the lifted curve, within reduced's reading).
 - Row (c2) is DELETED, superseded by the reviewers' turn-back row through runs/monotone_run.
10 Style:
 - on/at and on_lap share one body (`boxes` + `point_over`), as do derivative/rate_lap (`derivative_over`).
 - The free `advance` is retired (its join_smooth caller and the tests use Pieces::advance; doc links fixed).
 - One test net builder `general_net(pts, span)` is used by chart_curve_rows::general and both lap modules.
 - `RING_SPAN` documents why it is a constant (a sweep body topo cannot build).
 - #[expect(cast_precision_loss, reason)]; `over` → `parts_hull`.
11 review_cleave_nurbs_lane ×2 (subtracting_an_enclosed_m7_8_cube_refuses_before_the_void_door, a_disjoint_union_with_the_m7_8_cube_grafts_its_carriers) are RED ON CLEAN origin/main 3fff436b67, hosted probe 50631932416: "panicked at crates/topo/tests/review_cleave_nurbs_lane.rs:185:10: the unminted M7-8 cube is not a finished body: AtRestBody {…}" (finish now succeeds on the unminted cube). That is main's, not this PR's.

MUTANT TABLE (scratch env switches, one build; red rows by name)
- Ends::of as k + n·wind → lap_review_rows::a_second_lap_crossing_the_first_is_two_runs
- lapped ignoring n (deck arm shift 0) → a_lattice_turn_on_the_other_axis_moves_the_runs_reach, a_kernel_made_projected_row_is_lapped_as_reduced_reads_it, lapped_is_reduceds_reading_on_every_deck_and_lap
- params to nearest (float width, nearest) → a_members_parameters_enclose_its_place_outward
- author's (d), the float offset restored (lapped = reduced(place)) → lap_rows::a_run_across_a_smooth_join_is_decided_rising, lap_rows::a_kink_at_the_join_is_not_read_as_one_graph, lap_review_rows::a_second_lap_crossing_the_first_is_two_runs
- M1 restored (closed form moved by the chart's span) → a_closed_form_read_through_its_join_reads_a_member_where_params_places_it, a_run_read_as_one_graph_is_monotone_over_its_parameters
No mutant survives.

CLASS SWEEP (a lap or period formed from two widths; pattern: Pieces::of callers, `turns(`, `width`, CONIC_HALF_SPAN, "whole turns")
- present_curved_as Pieces::of(span = through span or own) → the M1 site, FIXED (Lap).
- lens_runs: pieces of its own span; copies are image turns of the chart; no parameter lap → not this class.
- present_wall's continuation: a wall's closed form, lift by turns where t-period = v-turn (σ = ±1) → one width, not this class.
- edge_piece's "moved by the whole turns" / unwrap by `width`: on this PR only a closed conic takes it, whose span is a whole turn → one width. The stacked unit generalises it with CarrierLaps.
- Params::nearest shifts by turns(k): wrong width for a closed SPLINE zero (period = span width) → FIXED on the stacked unit (Params::lap).
- ChartCurve::reduced (width = at(s1) − at(s0), the chart's own) and deck (turns) → one width.
- join_smooth / corner advance loop (Pieces over a through span, continued=false) → no lap.
- Image-space turns (copies, shifted, wrap, lift) → not parameter laps.

VERIFICATION
- topo fast set, hosted probe 50633148559 (76dc5c72c9; code = head): 5424 passed, 2 failed = the 2 tilted_cap base reds.
- sweep fast set, hosted 50634424842 (cd272fd0b6): 3055/3055.
- Diff slow rows (topo injective::): all 9 pass (new: second_lap 40 s, monotone 4.8 s, fuzz 4.3 s, now in nextest's slow set with times). injective:: whole: 717/717, 44 s.
- fmt 30 s; clippy -p topo --all-features --all-targets -D warnings 1 min 49 s clean; run-gates OK 2 min 8 s; work.py lint OK.

DID NOT GO AS WRITTEN
- Item 7 drops the classification rather than measuring the corners (that needs a sweep probe build).
- The body-level crossing-at-a-join companion is still unbuilt.
