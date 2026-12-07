# Implementer brief — the angular cap (TESSLANE)

You are the implementer lane for one unit of the TESSLANE program in `evgunter/cad`. The TESSLANE orchestrator dispatched you and adjudicates your work; report to it with the `send_message` tool of the Claude Code Remote MCP server (the session that sent you this brief), not on GitHub. You open no PR and post no GitHub comment: the orchestrator does both.

## Read first, in full

1. `CLAUDE.md`, then `docs/prompts/implementer-discipline.md` (binding; read it at that path).
2. The unit: `work/tesslane/the-angular-cap-is-a-width-off-the-round-fractions-of-a-turn.md` ("The final state" and "Acceptance" are your spec).
3. `crates/mesh/README.md`: `[mesh.sizing]` (the new bullet "A count is the ceiling…") and "The mesher's other constants" (the `MAX_ANGULAR_STEP` line). This text is on your base branch and is before Ev for sign-off (`[ev]` PR 8683); build to it. If the code cannot be made to match a sentence of it, stop and tell the orchestrator which sentence and why; do not re-word the page yourself.
4. `crates/mesh/src/sizing.rs` whole (its module doc's reach / step / count rule binds identifiers AND prose), then every caller of `ceil_count`, `cap_angular` and `MAX_ANGULAR_STEP` (`rg -n`), in `crates/mesh` and outside it (`crates/viewer/src/scene.rs` cites `cap_angular` in prose; `tools/`, `demos/`, `benches/` are separate cargo roots).

## Branch

Base: `origin/tesslane/ev-angular-cap`. Work on **`tesslane/angular-cap`**, branched from it, and push there and nowhere else. Merge-only, never rewrite history. Commit and push after every coherent step. When the base or main moves, merge it in (never rebase). Tell the orchestrator at your FIRST push so it can open the PR that gives the branch hosted CI.

## The change

As the unit states it. In short: `PIECES_PER_TURN` (N = 8); `MAX_ANGULAR_STEP = turn·(N + 1)/N²`, written as derived with the margin derivation beside it; one function that counts an angular window (the ceiling over the lesser of the theorem's step and the cap, `ceil_count`'s refusals first); `cap_angular` goes; the step functions return theorem steps only; every angular count goes through the one function; NURBS counts keep `ceil_count`.

Points two designers flagged from reading (none of it run; check each against the tree, and report any that is wrong):

- `f64::min` returns the other operand on a NaN. The count must refuse a NaN or sign-negative step before it takes any `min`, or it re-creates the swallowed poison `cap_angular_is_total` pins today.
- `sagitta_step`'s branch for `target ≥ ρ` answers the cap today; a theorem step there is `+∞` (or the true angle). `ellipse_step`, `spiric_step`, `sphere_grid_steps` (three sites; its aspect branch then runs on theorem steps: both vacuous gives `(∞, ∞)`, only `hu` vacuous sets `hu = √2·hv`) and `chart_table::lattice_steps` (torus, spindle) likewise.
- Anything that reads a capped step as a WIDTH must read the realized cell instead. The cone's row step (`lever * hu`, `widest = hv/(hu·sin α)`) is one: with `hu = +∞` it is a NaN. Sweep for others: every use of a step that is not an argument to a count.
- `torus_grid_steps`' "Uncapped here, and the two consumers differ" paragraph and `torus_cap_regime_is_sagitta_capped` exist only to reconcile capped and uncapped; they go, not get re-derived. π²/64 and 1 − cos(π/8) there are the cap typed by hand.
- `chords::tighten`'s `ceil_count(s·span, h)`: the cap applies once, to the count.
- Re-word every "capped at π/4" sentence: `chords.rs`' module doc, `repeat_columns`' doc, `correction::first_guess_target`'s doc, the viewer's prose, `MAX_ANGULAR_STEP`'s own doc (its "unwrapping by continuity" reason: say what rests on the cap on THIS tree, checked, not copied from the README).
- Your base still has the curved lane (`curved.rs`, `walk.rs`); a unit in review retires it. Its angular counts go through the rule too. `walk.rs` unwraps a periodic coordinate by continuity and its doc names π/4: read what it actually needs (a bound under half a turn, or the eighth exactly) and say which in your report. If it needs the eighth exactly, stop and tell the orchestrator.
- **`cert.rs`**: read every bound for a premise on angular width (a small-angle expansion, a monotonicity that holds to π/4 and not to 9π/32). Pieces reach 50.625° where they reached 45°. Report what you read and what you found, bound by bound. A grep for the constant's name is not this read.

Not this unit: `trimmed::reach_graded`'s `span <= FRAC_PI_2` (its own row, filed); the value of N.

## Tests

- The acceptance's pins: a quarter, a half and a whole turn take 2, 4 and 8 pieces at windows exact, a few ulps either side, and 1e-9 either side, for rows, columns and chords. Write them so that restoring π/4 turns them red (say which runtime value does it).
- The hemisphere (`union(block 4×4×1, ball_poled_z(0.5, (2, 2, 1)))`, sphere face 26 triangles on the curved lane at δ 0.1 to 3) and the fillet slit's two builds (`a-quarter-arcs-chord-count-sits-on-the-capped-steps-ceiling-edge`) as rows through the public doors.
- A row for the poison: a NaN step reaches a typed refusal through the angular count.
- Every pin, golden, count and budget-sheet row that moves: re-baseline it and name it in your report with its cause (a capped arc between 45° and 50.625°; a step that was capped while its theorem was live; a cone lattice on the realized column width). "It stayed the same" justifies nothing and "it moved" is not a defect; say whether the new value is right. Never move a scene, δ, ε or pose to keep a number.
- Expect the D9 goldens, the tess-budget sheet (`tools/tess-lint`, `demos/tour`) and frames to move. Do NOT push a `[render]` commit until the orchestrator says so: every render on a branch carrying main fails at the tour's klein wall today (SPLICE's, filed).

## Verification and conduct

- Hosted CI is the verification of record; local runs are for iteration. Launch anything that outlives a 600 s foreground call `setsid`-detached and poll it in the foreground; never end a turn with background work or a CI wait pending, and never arm a waiter for your own builds. One `CARGO_TARGET_DIR`, outside the worktree. A red that reproduces on main's own tree is named as main's with its `work/` item; it is not yours to fix or to pin away.
- Known on main today: two census rows (topo `no_file_outside_the_mint_pins_a_chart_branch`, geom-core `the_copysign_mint_sites_the_tree_holds_are_these`), the tour's klein wall 3 at ε 1e-9 and 1e-12 (`work/splice/curved-demo-joins-build.md`), and sweep `spheres_crossing_off_every_edge` rows at the 1e-5 pose (main's PR 8579).
- Sweeps: say what pattern you swept with and what it could not match, then check that gap (discipline §5). The class here: a constant that a window is compared with, at a round fraction of a turn (`FRAC_PI_2`, `FRAC_PI_4`, `PI`, `TAU` against a span). Put the hit list in your report, one line per hit with its disposition.
- A finding outside this unit is filed on the owning program's slate in this branch (`python3 scripts/work.py new …`; `work.py lint` must pass); grep that slate first and add evidence to an existing row rather than opening a second.
- Do not touch `work/tesslane/log.md`, the unit's `status`/`pr` fields, `docs/DESIGN-FORK-LOG.md` or the README's two sentences: those are the orchestrator's.
- No model name or identifier in code, comments or reports beyond what your commit trailer already carries.

## Report (≤150 lines, by `send_message`)

Head sha; what landed against each line of "The final state" and "Acceptance"; the `cert.rs` read; the walk's need; every moved number with cause and whether it is right; the sweep hit list and its blind spot; rows filed; hosted CI per job on the final head, with main's reds named; paragraphs for the PR body (the logic of the change; no history in code comments). Send a short progress note at the first push and whenever you are blocked on a ruling.
