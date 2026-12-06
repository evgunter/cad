probe-3, the bound in BOTH cases (your 04:54 addition; it reached me after my bound note went out, so this supersedes that note's right-hand side). Branch @ ecfb1461b7; probe/m27/bound2-summary.txt (per run).

READ, the driver (stackup.rs ~640-760):
 - `of_record: None` → it builds `evaluate::<f64>` with the record's options (gated). `Some` → it uses the handed one.
 - Then ONE unseeded `evaluate_recorded::<Dual64>` base, then one seeded pass per toleranced axis (`toleranced_params`, all of them), each `evaluate_recorded(doc, Some(&base), …)` with the base as memo prior (parameter-independent nodes reused, DL2). `stackup()` runs the same driver.
 - My earlier D ("0.47") was ONE `evaluate_recorded::<Dual64>` with the test's own options and no prior: a full run, i.e. the base pass's cost. It included neither the extra base run nor the memo reuse.
MEASURED now: the driver's sequence exactly (base, then n seeded passes with `Some(&base)`), in the same hook, beside F (gated f64), G (its gate), C (certify outside the gate). Over the 29 runs with n ≥ 1:
 - Σ F 227 ms, G 167 ms, base 58.0 ms, passes 65.3 ms.
 - A seeded pass costs 57–100% of the base on runs over 1 ms (mean per run mostly 70–100%), so the memo reuse buys little in this corpus. Most nodes sit in each seed's cone.
 - The base pass on its own is ≈ 0.26 F (Σ) — the same quantity as the earlier D/F.
DERIVED (K4 ≤ B + 4·(base − B), B ∈ [F − G − C, F − G], worse end; left = ⌈n/4⌉·K4 + G, the copy-out map unmeasured and not counted):
 (a) NO RECORD IN HAND, right = F + base + Σ passes. Corpus Σ left ≤ 273 ms (246 at the other end) vs right 351 ms: ratio ≤ 0.78 (0.70). Over 1 ms, one run exceeds 1: `the_traced_wall_moves_with_the_radius_at_dual_and_interval`, 1.36 (base 4.5 ms > F 3.3 ms). Tour plate (n = 3, 2 runs): ≤ 0.46 (0.41); worst 0.53.
 (b) RECORD IN HAND, right = base + Σ passes. Corpus Σ left ≤ 273 ms (246) vs right 123 ms: ratio ≤ 2.22 (1.99). The four-slot side LOSES: it pays the gate G again on the copied-out base, while the record already holds a gated body. Worst over 1 ms: `the_dual_pass_reads_the_radius_where_a_cell_meets_the_axis`, 4.41 (G 12.6 ms against base + pass 3.7 ms). Only the 4 runs with n ≥ 2 and a small gate come near 1. Tour plate: ≤ 0.65 (0.59); worst 0.90 (n = 3 helps: 4 dual runs against 1 four-slot run).
 In (b) the left side would come out ahead only if the copied-out base did not need its own gate (e.g. it were the record), which is the other design.
WHO HANDS A RECORD (READ, a scan of every call's `of_record` argument):
 - `sensitivities`: production callers 0. Tests: 10 pass `Some(&handed)` (m10_4_stackup_interval's drift/binding rows), 36 pass `None`.
 - `stackup()`: demos/tour 3 calls, all `None`; tests 2 `Some`, 40 `None`.
 - pncad re-exports both (pncad/src/analysis.rs) and calls neither. The Python binding does not bind them (pncad-py/src/py/analysis.rs:84-89). The viewer does not reference them. No editor/GUI crate in the tree calls either.
 - So today every non-test request is case (a). Case (b) is the editor's intended use, with no caller yet.
CAVEATS: single wall-clock runs, 2 test threads beside; sub-ms rows noisy. Item 3 of my previous note stands: the map/copy-out and the 5-number bodies are not priced; the four-slot tangent is priced at 4× although n ≤ 3. Nothing running.
