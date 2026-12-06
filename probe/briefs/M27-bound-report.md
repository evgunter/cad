probe-3, the K=4 BOUND (no prototype built). Branch @ 6473c774fa; probe/m27/bound-summary.txt (per run).

1. SPLITTING A ONE-SLOT RUN.
READ: a Dual64 run does NOT do the same value-channel work as an ungated f64 build.
 - It skips: every certify half (`Real::certified` runs nothing at a dual, dual.rs:497) and the edge certification at attach/reattach (f64's `policy_lane::certifying_attach`/`_reattach` mint AND certify; the dual's `minting_*` only mint). It also skips the lanes outside the gate: the quadrature in a Measure's mass properties (the dual takes the closed form or refuses `VolumeUncomputable`), and the shell/offset fit (refused at a dual). Admitted solves: 0 in the corpus.
 - It adds: the profile's guided lane pass beside the f64 first pass (Profile is 0.2 M of 649 M ops, Q6); memo keys over both channels; the record binding (`RecordBinding::of`, content pin).
MEASURED, to bound the split (same process, once per document, serial, opt 1):
 - F = f64 build; G = time inside f64's finish gate; C = time in f64 certify halves + edge attach/reattach certification OUTSIDE the gate (one depth-guarded timer: geom-core f64 `Real::certified` + topo f64 `attach_edge`/`reattach_edge`; it includes those calls' mint, so it is an upper bound on certify-only); D = `evaluate_recorded::<Dual64>` with the test's options.
 - Dual corpus, Σ over 124 runs: F 2.41 s, G 1.33 s, C 0.25 s, D 1.18 s.
 DERIVED: the dual's value-channel base B lies in [F − G − C, F − G], so its tangent share D − B lies in [D − (F − G), D − (F − G − C)]. Corpus Σ: B ∈ [0.84, 1.09] s and tangent ∈ [0.09, 0.34] s, i.e. 8–29% of a dual run. Not isolated: the quadrature in Measures and the profile/memo/binding extras (unmeasured, small by Q6's op shares). Isolating exactly would need the same dual run with tangent arithmetic turned off (no such hook; a `Dual::<f64>` with a dummy zero-cost tangent is the cheap way, about 1 h).

2. THE BOUND (DERIVED from the measured F, G, C, D; per run, at whichever end of B's range is worse).
 - n ≤ 3 everywhere, so ⌈n/4⌉ = 1. Four-slot run K4 ≤ max over B of B + 4·max(D − B, 0).
 - left = K4 + G (the gate on the copied-out base taken equal to the f64 build's measured gate; the map/copy is NOT measured, not included).
 - right = F + n·D.
 Dual corpus, 29 runs with n ≥ 1: Σ left ≤ 288 ms (257 ms at the other end of B), Σ right 317 ms; ratio ≤ 0.91 (0.81).
 Per run: ≤ 1 in 20 of 29. All 7 runs with F < 0.1 ms exceed 1 (1.02–2.63; worst `m10_4_r1_probes_interval::r1_worst_case_is_the_range_not_the_linearization_on_a_cubic`, F 20 µs, D 82 µs: fixed costs and timer noise dominate). Of the 22 runs with F > 1 ms, three exceed 1:
 - `the_traced_wall_moves_with_the_radius_at_dual…`, 2.24: D 4.8 ms > F 3.3 ms, so the tangent share is the largest seen;
 - `a_loft_section_dimension_seed_is_not_a_silent_zero`, 1.07;
 - `tangent_poison_forfeits_its_uses…`, 1.06.
 Largest run (`the_guided_dual_pass_evaluates_the_build_paths_nodes…`, n = 1, F 73 ms): 0.94.
 Tour plate, 2 runs (n = 3): Σ left ≤ 43.7 ms, right 83.3 ms, ratio ≤ 0.52 (0.47); worst 0.55.
 So the bound passes summed, but not with a wide margin on the corpus (0.81–0.91). It passes widely only where n = 3 (tour 0.5). With n mostly 1, the four-slot design wins only by dropping the f64 build's non-gate share, against a tangent priced at 4×.

3. HOW FAR IT CAN BE WRONG (READ / DERIVED):
 - Left too HIGH (pessimistic): the bound charges 4 full tangents for n = 1–3 (a K-slot run pays only the slots it seeds unless the scalar is fixed at K = 4, and a fixed K = 4 pays all four). The four slots share each op's partials, branch choices (abs/min/max/`select_le_zero` decide once on the value) and DL5.2 re-entry Jacobians (F′ once, ∂F/∂p per slot). C includes the f64 mint, so B's lower end is too low.
 - Left too LOW (optimistic): the map/copy-out at every finish is not counted (unmeasured, and the map does not exist); bodies carry 5 numbers per stored number instead of 2 (allocation, clone and memory traffic scale with it); the base gate is assumed to cost what the f64 build's gate costs; the edge certificate must be re-minted at the base (the one field a map cannot carry), which today's G may not fully contain because part of it sits in C.
 - Right side, both ways: the real stackup runs an UNSEEDED dual base plus n seeded passes that reuse it through the memo (stackup.rs:688-700). Real right = F + D_base + Σ passes over each seed's cone: higher than F + n·D when cones are whole (+1 run), lower when cones are small. The memo per slot: a K-slot run's DL2 key holds all four tangents, so reuse across passes needs all four seeds equal; one-slot passes reuse per parameter.
 - Timer noise: single runs, wall clock, 2 test threads beside; sub-ms rows are not trustworthy individually.
Nothing running.
