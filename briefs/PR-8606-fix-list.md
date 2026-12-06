# PR 8606 (pole least count): fix list from the review

The review approved with fixes, no MAJOR. The code stands. Everything below is small; do it as one push on `tesslane/pole-least-count` (merge, never rebase), poll hosted CI to `gate ok`, and report in one message (head, what you did per item, the PR description's changed paragraphs). The reviewer's whole report is under the list.

Taken:

1. **MINOR-1: the item file and the PR body say the guard raises no count on main "because every span the chart lane reads today is a pair of copies a whole period apart". False, demonstrated**: `common::sphere_wedge(θ)` cut by a brick's plane `x = xc` (the lune cut off-iso, both poles kept) goes to the chart lane with pole sides spanning the whole box, and the guard fires (2 → 4 on main, 2 → 3 here) at θ 0.6, 1.0 and 1.5. Reproduce it first. Then: delete the causal sentence from the item and the description; say what is true (no row of the suites or the tour holds such a face, the probe's reach; a cut sphere wedge is one, built through the public doors, and its mesh moves from 4 columns to 3, sound at every δ tried); correct the description's "Nothing else moves" and "cannot refuse" paragraphs to match.
2. **NOTE-1: add the reviewer's row** as an ordinary test, in the shape it gives (θ ∈ {0.6, 1.0, 1.5}, the wedge ∩ the brick through `boolean_op_with(Intersect, …)`, `check_mesh_acceptance` at δ ∈ {0.2, 0.05}), and make it pin what this unit changes: on at least one cell assert the face's column count (or the triangle count that follows from it) so the row is red under doubling. Time it alone; 0.25 s or more goes to the slow set.
3. **MINOR-2: `repeat_columns_holds_every_pole_side`'s second assertion** (`nu >= oracle`) can now fail only if `nu < start`. Delete it, or replace it with what the row is still for and say so in its doc; do not leave an assertion that cannot fail.
4. **MINOR-3: an off-by-one at the upper end of "between" survives both rows** (`u > a && u <= b`). Add a fixture with a column exactly on a span's upper end, red under that mutant; run the mutant.
5. **NOTE-2: one witness whose answer is even**, so "next odd" fails a row.
6. **S5: the function doc cites `[mesh.sizing]` for "the guard is not a bound", and the page has no sentence on the guard.** Say it in the doc's own words without the citation. Do not edit the README page.
7. **S3: `work/lathe/the-main-merge-drops-mains-pole-form-and-pole-side-column-intents.md` cites the row by its old name.** Re-point the citations at the new name, and where that item says its measurement is "against main's rule" add one dated line saying the rule is now the least count and what the row holds against. Change nothing else in another program's item.

Not taken (no action; recorded by the orchestrator): S1 (the guard reads every pair of an id's copies, not only the polygon's sides; filed by the orchestrator as a row of its own), S4 (a closed form for the count; the search is bounded by the lattice's own size), S6 (the 85-face figure is re-taken by unit 6), S7 (`curved::pole_columns` retires with unit 6).

Unit 6's branch has merged this one and merges it again after your push.

---

# Review: PR 8606 `tesslane/pole-least-count` @ b1dd52a401 (FULL + style)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The code is right; one sentence of the item file and PR body is false (demonstrated), and one assertion of the second row cannot fail. Check runs on this exact SHA: `gate ok`, lint, test (app), budget meter + falsifier, closure tests, merge ref all `success` (read at the end of the review, not at the start, when three were still in progress).

## Claims
1. **Clears the guard — HELD.** `one_between` and `lattice_candidates` (trimmed.rs ~2735) use the same expression `u0 + (u1-u0)*(i as f64/nu as f64)`, `i in 1..nu`, the same `(u0,u1)` (the caller's trim box, trimmed.rs:649/657) and the same `nu`. Strict both ends. E2E: 40 cut-wedge configurations through the public API (below), 11 of them with least≠doubling, all pass `check_mesh_acceptance` with the debug census on.
2. **Least — HELD by construction.** Steps from `nu` by exactly one (`(nu+1) as f64` is exact, `ceil_count(x,1.0)` returns it or refuses at 2^24) and returns the first count where the guard is quiet. Python port agrees with the real function on every row of both tests.
3. **Ends, nothing refuses — HELD, with the cost stated.** Doubling's answer clears and is ≥ start, so least ≤ it < cap. Steps: at most `2L/w_min − start` (L box width, w_min shortest span). Brute force (200k random single spans, grids at 6 widths, 100k span pairs): long runs occur only when a span is about 1–2 column spacings wide; worst is a span touching a box end, width w: start `L/w+1` runs to `2L/w+1`, i.e. about `start` steps and an answer ≈ 2×start (same as doubling there). Each step is `O(nu × spans)`, so worst total is `O(nu² × spans)` against doubling's `O(nu × spans)`; that is the size of the lattice itself when rows ≈ columns, and only reaches seconds near nu ~ 10⁵. Not noticeable at any count a face can mesh.
4. **Nothing on main moves — FALSIFIED as written; the rows partly pin the contract.** See MINOR-1, MINOR-2, MINOR-3.
5. **Docs — function doc and first test's doc HELD sentence by sentence** (even counts 2..20 → 1 between, odd 3..9 → 0, 11..21 → 2: computed). Item file: MINOR-1. `[mesh.sizing]` page: no sentence describes doubling, old or new; it never mentions the guard at all (Style S5).
6. **Other** — S1–S6.

## Findings
**MINOR-1 (DEMONSTRATED) — the item file and PR body say the guard raises no count on main "because every span the chart lane reads today is a pair of copies a whole period apart". False.** `work/tesslane/the-chart-lanes-pole-guard-doubles-…md` ("On main it moves no face…") and the PR body. `common::sphere_wedge(θ)` ∩ `brick((-2,xc),(-2,2),(-2,2))` (plane `x = xc` cuts the lune off-iso, both poles kept) goes to the chart lane with pole sides spanning the whole box, not a period. Probe line, θ=1.0, xc=0.8, δ=0.2: `box=(0,1) start=2 least=3 doubling=4 spans=[(0.0,1.0),(0.0,1.0)]`. Guard fires (2→4 on main, 2→3 here) at θ=0.6 (δ=0.05; xc=0.5 δ=0.01), θ=1.0 (δ=0.2, 0.1), θ=1.5 (δ=0.2), both xc. So meshes of bodies main meshes today do move; the probe's suites simply hold no such body. The moved meshes are sound (acceptance green at every configuration, δ ∈ {0.2,0.1,0.05,0.01}, θ ∈ {0.6,1,1.5,2,3}). The causal sentence should go and "nothing moves" be scoped to the suites measured.

**MINOR-2 (BY-INSPECTION, logically certain) — `repeat_columns_holds_every_pole_side`'s second assertion is now `nu >= start` in disguise.** The oracle is the least n ≥ start clearing the sides; the first assertion already says `nu` clears the sides; so `nu >= oracle` can fail only if `nu < start`. Under doubling the oracle was an independent count. Doubling, step-2, step-3 mutants all leave this row green (port). The row still pins what the first row does not: guard-returns-input on four shapes, and the lower strictness (`u >= a` goes red only here: "two pole sides, from 12", column on 0.2 at nu 20).

**MINOR-3 (DEMONSTRATED) — an off-by-one in "between" at the upper end survives both rows.** Real mutant `u > a && u <= b`: both tests PASS. (`0..=nu` and `1..=nu` ranges also survive, in the port.) Pre-existing gap, but the brief asks: no fixture puts a column exactly on a span's upper end.

**Mutants on `repeat_columns_answers_the_least_count_that_clears`:** doubling RED (real: left 32, right 3); step two RED (port: 22); returns input RED (real, both rows); `u >= a` green here, red in the second row (port); `u <= b` green in both (real).

**NOTE-1 (DEMONSTRATED) — no suite row meshes a face on which the guard fires**, by the PR's own probe; the guard's only rows are unit rows on hand-built polygons. The cut wedge above is such a face through a public door. Test worth keeping (in `tests/r2_bool_door.rs`' shape): for θ ∈ {0.6, 1.0, 1.5}, `finished(sphere_wedge(θ))` ∩ `finished(brick((-2.0,0.8),(-2.0,2.0),(-2.0,2.0)))` via `boolean_op_with(Intersect, …, Realized)`, then `check_mesh_acceptance(&body, δ, None)` at δ ∈ {0.2, 0.05}. About 1 s total in debug.

**NOTE-2 (BY-INSPECTION)** — every witness whose answer differs from its start has an odd answer (3, 13, 15); a "next odd" search passes both rows (port). Low value, one even-answer witness would close it.

## Style
- **S1 (likely) — the fix leaves an instance of what it removes.** trimmed.rs `repeat_columns`, `spans`: every pair of an id's `u`s is read, not only polygon sides. Fixture "two pole sides of one pole", start 2: the guard answers 6 where the sides alone clear at 2 (port), for cross pairs (0.26, 0.61) etc. that bound no side. By the PR's own argument those are columns nothing asked for. Whether a cross pair can carry #678's fan I could not tell.
- **S2 (sure) — Q3**: MINOR-2 above; the assertion's message ("below the pole sides' least") reads as a real comparison.
- **S3 (likely) — Q4**: `work/lathe/the-main-merge-drops-mains-pole-form-and-pole-side-column-intents.md:47,82-90,103` cites the old row name `repeat_columns_doubles_past_one_column_between` and says item 3 is "measured against main's rule" (the doubling rule). The row that measured that is gone; the test doc still points at that item as its warrant. Doc rotted, code right.
- **S4 (unsure) — Q7**: each step recounts every column of every span with a filter over `1..nu`; a span's count has a closed form (two floors). Not how I would write a search that can take `nu` steps. Works.
- **S5 (likely) — Q5**: the function doc leans on "`[mesh.sizing]`: the guard is not a bound", but `crates/mesh/README.md` `[mesh.sizing]` has no sentence on the guard, on #678, or on any count raised for a reason other than the bound. The citation points at a page that is silent on it.
- **S6 (unsure) — Q2/Q6**: the item file's "85 pole faces at 4 against 3 (1.33 times the triangles)" rests on a measurement on another branch behind a switch (`CAD_MESH_POLE_LEAST`) that is not in this tree; nothing here re-takes it. I did not read that branch.
- **S7 (unsure) — Q1**: `curved::pole_columns` (`nu == 2 → 3`) and `repeat_columns` are now two spellings of one rule with one answer on a whole-box pole side; the doc says "`curved::pole_columns` carries the argument". Two homes, reconciled by prose.
- **PR sweep, what it could not match**: its pattern keys on "doubl"/`*= 2`; it cannot see MINOR-1's sentence (no such word) or S3 (a test name in a work file). My sweeps: `repeat_columns` across `*.md/*.rs`, `doubl` in trimmed.rs, guard words in the README.
- **Questions exercised**: Q1 (grep for the twin; found S7), Q2 (S5, S6), Q3 (mutants, MINOR-2/3, NOTE-2), Q4 (S3), Q5 (S5, README page read), Q6 (S6), Q7 (S4), fix-mints-instance (S1). **Q8 not exercised**: trimmed.rs is ~6500 lines; I read `repeat_columns`, its caller, `lattice_candidates`, `singular_row_shape`, the emit census and both tests, not the file end to end.

## Executed
- `cargo nextest -p mesh repeat_columns` at the head: 2/2 green.
- Real mutants in `repeat_columns` (lib test binary): doubling, returns-input, `u <= b`.
- Python port of the guard and both tests (checked against the real doubling mutant's 32): 13 mutants.
- Brute-force step counts (above).
- Temporary probe (`RC_PROBE` eprintln printing start / least / doubling / spans) plus a temporary cut-wedge test: 5 θ × 2 cuts × 4 δ, tessellate + `check_mesh_acceptance`, debug assertions on.
- `scripts/work.py lint`: ok. Tree restored clean; nothing committed or pushed.

## Read only
PR 8606's description and check runs; `curved::pole_columns` and its doc; `cdt::ids_at_two_uvs`; `sizing::ceil_count`; `tessellate::route_of`; `crates/mesh/README.md` `[mesh.sizing]`; the item file in full; the three standing docs. Did not run the pinned suites (they ride the gate, which is green on this SHA). No `analysis/` branch fetched, no other PR thread read.
