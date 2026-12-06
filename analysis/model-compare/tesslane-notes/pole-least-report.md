pole-least-count implementer: the full report (ignore my previous message's "$(REPORT)" placeholder). Branch tesslane/pole-least-count @ 5d5d2e38a5 (one commit on af6583c77f, off main 05969f23a5), pushed.

# (a) Report

**Change.** crates/mesh/src/trimmed.rs, `repeat_columns`: steps the count by one (through `ceil_count(nu + 1, 1.0)`, so the cap stays) and returns the first count at or above the one handed in that clears the guard, instead of doubling. Doc re-worded to the rule: the least clearing count; the guard is not a bound, so it adds no column past that count; termination: once the spacing is under half the shortest span every span holds ≥ 2 columns, so the least clearing count is at most the first count that small; `ceil_count` caps the search. "the doubling is what keeps one column off a short one" → "the search is…". No env switch.

**Never refuses where doubling meshed (argument).** Doubling's answer d is a clearing count ≥ start, so the least clearing count ℓ ≤ d; the step-one search visits only start..=ℓ, all ≤ d < cap.

**1. Unit test.** `repeat_columns_doubles_past_one_column_between` → `repeat_columns_answers_the_least_count_that_clears`. Witness: the pole side u∈[0.45,0.55] on [0,1] has one column between at 2, 12 and 14, none at 3 and two at 13 (asserted as a table). Rows: handed 2→3, 3→3, 12→13, 13→13, 14→15 (exact). A count that does not clear (2, 12, 14) fails; one more than needed (4, 14) fails. Seam band [0,2π]: handed 2 → 3 (was 4), handed 8 → 8. Confirmed it bites: under a doubling mutant it fails with "handed 2 … left: 32, right: 3".
`repeat_columns_holds_every_pole_side`: its oracle re-stated as the least count clearing the pole sides alone (+1 instead of *=2); the doc's "that rule doubled" history removed; the `nu >= oracle` claim holds (pole sides ⊂ spans read).

**2. Rows that move: none found.** Probe (temporary worktree, not committed): `repeat_columns` computed both counts and logged every face where the guard raised the count at all, with triangle counts in both modes. Ran over:
- mesh full suite incl. slow (release): 597/597, 0 faces where the guard fires;
- mesh + sweep `--profile ci`, both modes: 3546 tests, 0 faces where least ≠ doubled;
- topo + editor-core `--profile ci`: 7993 passed, 0 faces;
- demos/tour full (release): 110/111, 0 faces (the one failure is below and unrelated);
- positive control, the tilted ball pair at 60 δ in [1e-3, 0.3]: `repeat_columns` is reached on every pole face, but every span is a seam/pole copy a whole period apart on the box [0, 2π] (start 8..95), where ≥ 7 columns already stand between; the guard never fires.
So on main no golden, triangle count or frame moves; nothing rises, nothing refuses. **This contradicts the row's "a defect on main … on every sphere face with a pole the chart lane takes today"**: the 85 faces at 4→3 columns are the rectangle faces the measurement's CAD_MESH_RECTANGLES_ON_CHART_LANE switch sent to the chart lane (narrow box, start 2). On main the guard binds only once unit 6 routes those faces here. This change is that unit's precondition and moves nothing by itself; the 1.33× → 1× fall shows up when unit 6 lands.

**3. Sweep for "doubling keeps every column".** Shape: `doubl\w*|\*= *2\b|2\.0 \* nu|nu \* 2|keeps every column|count never falls` over crates/, docs/, work/ and memories/, filtered to column/nu/pole/lattice context; plus `repeat_columns|pole.side.column` over all .rs/.md files.
- trimmed.rs `repeat_columns` doc and loop — fixed.
- trimmed.rs "the doubling is what keeps one column off a short one" — fixed.
- trimmed.rs both `repeat_columns` unit rows — fixed.
- trimmed.rs `singular_row_shape` doc, the `tessellate_trimmed` comment, the emit-pass comment — name the function, not its search; still true.
- curved.rs `pole_columns` — already the least count; not this unit.
- topo boolean/section_cert/cone_pair_search.rs `ruled` (`nu *= 2` on refusal) — a resolution search whose SHIFT relies on dyadic grids sharing no column; a different guard; not this unit.
- the "steps doubled" rows in trimmed.rs/curved.rs (`correction::tests::forced`) and sizing.rs "doubling the pole band" — step-size test mutants, not this guard.
- work/ rows naming `repeat_columns` (no-door-builds-a-trimmed-spindle-face, the-sphere-trim-shape-refusal-…) — name it as the guard and do not rely on doubling.
Blind spot: the shape cannot match a caller that relies on monotonicity without the word. Second pass: the only callers are `tessellate_trimmed` (analytic arm) and the two unit tests; the caller reads only the count (`lattice_candidates`, `trimmed_metric`). mesh README and DESIGN.md: no "doubl…" about columns.

**4. D9 goldens / tour budget.** Both `d9_mesh_goldens` rows pass unchanged. The tess-budget covers NURBS faces only (`mesh::budget`), and `repeat_columns` is the analytic arm; the tour logged no face. No [render] needed.

**Unrelated, seen in passing (not filed; the nightly is yours):** demos/tour `eps_regression::tour_runs_green_at_eps_1e_6` fails in release at this base: the lily's `wall_probes` call `topo::union(lant, arch)` → `CurvedPairUnsupported { op: Union, site: InteriorLoopGuard, face Cone 5v1 vs Torus 3v1 }` (demos/tour/src/lily.rs, "the lantern welds onto the arch"). It is on the topo side, before any meshing; this change cannot reach it.

**Ran on this branch:** `cargo nextest run -p mesh --profile ci` 495/495; `cargo nextest run -p mesh` incl. slow 597/597; `cargo clippy -p mesh --all-targets --all-features -- -D warnings` clean; `cargo fmt --all -- --check` clean; `python3 scripts/work.py lint` ok. No public signature changed, so demos clippy is not needed. Hosted CI not run (no PR).

# (b) PR body

**mesh: the chart lane's pole guard takes the least column count** (`the-chart-lanes-pole-guard-doubles-its-columns-where-one-more-clears-it`)

`trimmed::repeat_columns` now returns the least column count at or above the one handed in that clears #678's guard (no mesh id at two chart places with exactly one lattice column strictly between two of its `u`s). It steps by one, where it used to double. `[mesh.sizing]` asks for the coarsest step the bound allows and the guard is not a bound, so doubling laid columns nothing asked for. The curved lane already takes the least count (`curved::pole_columns`). The old doc's argument for doubling ("keeps every column it had") was about the search order; the caller reads only the count. Termination: once the spacing is under half the shortest span every span holds two columns, so the least clearing count is at most the first count that small; `ceil_count`'s cap stays. It cannot refuse where doubling meshed: doubling's answer is itself a clearing count ≥ the start, so the least one is no larger.

Rows that move: the unit row `repeat_columns_doubles_past_one_column_between` becomes `repeat_columns_answers_the_least_count_that_clears` (2→3, 12→13, 14→15, seam band 2→3, 8→8; red under doubling). `repeat_columns_holds_every_pole_side`'s oracle is now the least count. Nothing else moves. A probe that logged every face where the guard raises the count found none over the mesh suite (incl. slow), the mesh+sweep and topo+editor-core ci sets, or the tour: on main every span the chart lane reads is a copy a whole period apart, where the step cap already puts seven columns between. The 85 pole faces measured at 4→3 columns are the rectangle faces that unit 6 (`rectangle-faces-move-to-the-chart-lane`) routes here; this change is its precondition. D9 goldens unchanged; tess-budget (NURBS faces only) and tour frames unchanged; no [render].

Sweep (`doubl\w*|\*= *2|2\.0 \* nu|keeps every column|count never falls`, in column/pole context): the `repeat_columns` doc, its loop, the "doubling is what keeps…" line and both unit rows — fixed. `singular_row_shape` doc and two `tessellate_trimmed` comments — name the guard, unchanged. `curved::pole_columns` — already the least count. topo `cone_pair_search::ruled` `nu *= 2` — a resolution search relying on dyadic grids, not this guard. The "steps doubled" correction mutants — step-size test levers, not this guard. Blind spot (monotonicity relied on without the word): the only caller reads the count alone.

Ran: mesh `--profile ci` 495/495; mesh full incl. slow 597/597; clippy `-p mesh --all-targets --all-features`; fmt; `work.py lint`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B3Hx3f4eXKZukQXbyX
