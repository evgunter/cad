PR 9351 — second reviewer, report on frozen head e59df31466 (branch had not moved; first-parent non-merge commits c717fb3e60..e59df31466 are the unit's 14). I read no tesslane/review-division-* branch, no analysis/ branch, no PR thread; only the check runs.

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. One spec deviation demonstrated (merge chains), one test gap that could hide a sizing breach (adjacent declines), the rest held where I ran it.

**Claims**
1. Division as stated — HELD where run. My own differential (below): 687 meshings of bodies the unit did not measure (torus of tube 0.1/0.03 halves, 0.1/0.02 quarters, less box x>c for 23 values of c in [−0.92, 0.84], ylo −2 and 0, δ 1e9/0.02/0.004). Head: 0 refusals, all check_mesh + check_winding clean, and no rim point inside another run rim's chord span on any face where the base also held it. NOT built: chains of ≥3 lattice faces with a cut, closed runs, cone rims at two radii. My revolved pipe (cylinder–cone–torus arc–cylinder) meshes whole at 3 δ on both trees, but the boolean refused all 42 box cuts of it on both trees, so it says nothing about cut chains. Charts with opposite senses: by inspection only (`runs`, `Map`).
2. Rim and run membership — HELD by inspection: `rim_of` (V-held coordinate line, Harmonic angle channel, circle carrier, radius > 0, entry ≠ exit) and `lattice_row`. A seam (U-held) and a degenerate edge are excluded. An oblique near-rim is not a coordinate line, so it is not a rim.
3. Order — HELD by inspection only: every walk is a BTreeMap or a sort; root is the least FaceKey. Not run at 1/4 threads.
4. Merge — FALSIFIED (MINOR-1).
5. Floors — not exercised by me. My two-declines bodies were held fine by the short-arc floor, which is a real-body floor case beside the author's constructed one.
6. Declines — PARTLY: no counter-body found, gap by inspection (MINOR-2).
7. Memo — HELD by inspection. `DivisionInputs` holds means, step, merge, map, lines (θ, here-u, point, declinable) and carried. A pass-1 lookup can never see a pass-2 key, because pass 1 always lays with nothing declined.
8. Sizing and regressions — HELD on my set: 31 base refusals (FoldedTriangle) now mesh on head, 0 meshings went the other way, every head mesh is valid. Base red rows checked: `d9…every_corpus_body…` fails identically on base and head (pinned_wedge δ0.01 fba5609fdc2b9c4a, corner_pinned_through_three δ0.03 ac62579558e13fb5), so that claim holds.
9. Constants — NOT re-measured (out of time). By inspection nothing guards the 1.5-vs-2 window; the lemma owed is filed.
10. Moved goldens — not traced; the apex read is the lane's own walk choice (NOTE-2).
11. Mutants — one of my own, the chain merge (MINOR-1). The author's table was not re-taken.
12–13. ε rows and cost — not run beyond my probe timings (head ≈ base, 0.016–0.33 s per meshing in debug).
14. Pages — see Style Q5.
15. Re-read — HELD by inspection. Order is read_once(∅): pass 1 → declines → pass 2 (Unread, cannot decline); then read_once(raised), the same two passes. A raised run re-settles from n+1 with `own` reset. The bound is 2π/(ceil(2π/step)+1) as ruled. No loop: Means::Unread ends a reading, and there are two readings. No public-door body that is both raised and declining was searched.

**Findings**
- **MINOR-1** `crates/mesh/src/division.rs` `lines_at` (the `unwrapped[j+1] - unwrapped[i] <= merge` cluster loop). A cluster is read against its FIRST member only. So a within merge of b, b within merge of c, a not of c gives two lines {a,b} and {c}, where the text's "within LINE_MERGE times the division's step of one of them … are one line" gives one. Consequence, BY-INSPECTION: the rim owning b keeps its point at b and can take a chord point at line c, under the merge away, which is the unresolvable pair the merge exists to remove. DEMONSTRATED: row `division::tests::review_a_chain_of_near_lines_is_one_line`, red at the head (lines [(1.0, [e1,e2]), (1+1.2m, [e3])]), commit b37c81b3b on tesslane/review-division-second. Class: code/spec deviation. Not reported by the author; the mutation table has no chain row.
- **MINOR-2** `division.rs` `lay_run` (the `declinable` loop) together with `tessellate.rs` `read_once` (the `declined` union). Each point is judged declinable against its neighbours as laid. The union of every face's declines is then laid with no joint re-check. Two adjacent division points declined on one rim (one by each end's fold, or by two faces of the run) leave one piece spanning both, past the bound. BY-INSPECTION; the over-δ certificate should then refuse or re-read rather than pass silently. My search (54 meshings: a rim arc holding two points, ends 0.0127–0.09 of a step inside, δ set for nine a turn, tubes 0.001/0.01/0.03) found none: every one meshed with rim sagitta ≤ 0.44 δ, because the floor kept the short arc finer. Class: test gap (no row lays two neighbouring declines).
- **NOTE-1** my run-wide check counted interior points of head meshes inside a run rim's chord span (e.g. torus r 0.1, c 0.84, δ 4e-3: 8; base far more). It cannot tell a lattice node from a correction-inserted side-middle, so it is not evidence against claim 1. Unsure.
- **NOTE-2** the route_rows K-stream re-pin: `lattice_row`'s lazy apex read is the lane's walk choice (`walkable`), i.e. implied by "membership is the lane". It is not a new behaviour.

**Spec deviations:** MINOR-1 (not reported). The decline's per-point bound read under a joint decline (MINOR-2) is not stated by the text either way (not reported).

**Rubric:** idiom/structure 3 (two 9–10-argument fns under too_many_arguments allows; a re-derived guard); test quality 4 (rows pin the real contract through the door, closed and wound and division-held; missing chain-merge and joint-decline rows); doc honesty 4 (untraced items stated as untraced; the one module-doc mismatch is under Q5).

## Style
- Q1 `division.rs` `settle`'s `one_between` re-derives `trimmed::repeat_columns`; it is self-declared ("repeat_columns' shape, composed here"). The two can drift. sure.
- Q1 two spellings of "is this edge a rim": `division::rim_of` (coordinate_line axis V) and `trimmed::straight_row` (`Some(false)` = rim). Their docs do not refer to each other. sure.
- Q1 `division::asked` re-reads the walked-face lattice ask through `AnalyticRow::of` + `chorded_to_lattice`, beside `lattice_row`. That is a second door onto "who lays a lattice". likely.
- Q5 the module doc ("one line at the least of them in θ") vs the code: the line stands at the first member read from past the widest gap, anchored non-transitively (MINOR-1). sure.
- Q2/Q3 `tessellate::touched` doc: "Meshing every face again would give the same bytes, so no row tells the two apart" is an unenforced invariant. Renaming correctness rests on it, guarded only by the `renamed` assert. likely.
- Q7 the fold's `unreachable!` for `Answer::Declines` holds only because a declining face's `FaceDivision` always differs after the decline. That is true today (its line goes) but held by convention, not by type. unsure.
- Q6 the `LINE_RESOLUTION` "16 in its place passes everything measured" and the 1.5/2 window have no register or guard. The lemma is filed (scheduled); the measurement claim at the site is not marked unguardable. likely.
- Q8 read division.rs production half end to end (1–1062); test half partly; trimmed.rs only the touched regions.
Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7, Q8 (partial); Q4 not exercised.

**Executed:** base c717fb3e60 and head built in separate targets; probe `review_probe_division_differential` (687 meshings each tree, diffed); `review_probe_two_declines_on_one_rim` (54, head); rim inspection of the c −0.92 cell (its 9δ "rim" was a straight box edge my detector caught, the same on base, discarded); the chain-merge unit row; the d9 corpus row on both trees. The probe file is scratch, not pushed (print-only). **Read only:** memo.rs, chords.rs, tessellate.rs diffs, trimmed decline/verdict/lattice_columns, the README spec.
