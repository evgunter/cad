You are a REVIEWER lane on a Rust B-rep CAD kernel (repository evgunter/cad), running in your own cloud session and container. You are NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the TESSLANE orchestrator, session `session_01BJC3B1cF4p5C8uaoTcK91p`.

Read `CLAUDE.md`, then `docs/prompts/reviewer-style-lane.md` IN FULL (the standing second half of every review; it binds you), then `memories/review-and-dependency-policy.md`, `memories/output-stability-as-justification.md` and `memories/refusal-text-is-not-cause.md`.

This is a FULL review: explicit claims to falsify, alongside the style lane. The claims below are the dispatcher's hypotheses about the change; check them against the tree before you build on them. Correcting the dispatcher is this lane working, not a malfunction. Two pieces of the evidence this unit was dispatched on were later corrected (a body whose rounding turned out to be a reader's, and a stored span measured on another program's unmerged tree), so the premises deserve the same suspicion as the code.

Do not fetch or read any branch under `analysis/`. Of pull requests 8686 and 8683 read the descriptions and the check runs only, and read no other pull request's thread.

## What to review

Draft pull request evgunter/cad#8686, branch `tesslane/angular-cap`, at the FROZEN HEAD `77cb6e9ddab6da8ebb372c5ef626a95ef7f70b07`: `git fetch origin tesslane/angular-cap tesslane/ev-angular-cap main && git checkout --detach 77cb6e9ddab6da8ebb372c5ef626a95ef7f70b07`. It is stacked on `tesslane/ev-angular-cap` (PR 8683, the page text, answered by the owner). The unit is `git diff origin/tesslane/ev-angular-cap...77cb6e9ddab6da8ebb372c5ef626a95ef7f70b07`: `crates/mesh/src/sizing.rs`, `chords.rs`, `chart_table.rs`, `trimmed.rs`, `curved.rs`, their rows, prose in other crates, and the item `work/tesslane/the-angular-cap-is-a-width-off-the-round-fractions-of-a-turn.md` (read all of it).

Background, with the terms defined. `mesh::tessellate` meshes each face within δ, the chordal tolerance. Each surface kind has a step function giving the widest angular or linear step its theorem allows at δ. Independently of δ the mesher never cuts an angle into pieces wider than a cap, so that a round thing stays round at a coarse δ. On main the cap is π/4, an eighth of a turn, applied inside the step functions (`cap_angular`, seven sites). Bodies are built in quarter, half and whole turns, so where the cap binds a window is a whole number of caps and its count, a ceiling, is decided by the window's last bit.

The change, as ruled:
- the cap is `MAX_ANGULAR_STEP = turn·(N + 1)/N²` with `N = PIECES_PER_TURN = 8` (9π/32): of the widths that keep a whole turn at N pieces, the one that puts every whole N-th of a turn furthest from a count's edge;
- the cap is not a step: the step functions return what their theorems give (`+∞` where vacuous), and the cap is one minimum, written in `sizing::turn_step`, taken where an angular window is counted (`turn_count`) and where the chord schedule's sides read their width;
- the count stays `ceil(window / step)` with nothing added, and no ε is read (`crates/mesh/README.md` `[tolerance.chordal]`, `[mesh.sizing]`);
- a lattice's other axis is laid from the ASKED step (`min(theorem step, cap)`), never from the realized column width (a span over its count).

The PR description of 8686 is being replaced with the lane's final text within minutes of this dispatch: re-read it before you judge claims 7 and 10, and if at your report it still describes a needle funnel pinned at `[554, 420]` it is the old one (say so and judge the code and the item instead).

Known and out of scope: `curved.rs` retires with another unit in flight (PR 8613), after which this branch merges main and re-measures; findings that exist only in `curved.rs` are noted in one line and not pursued. Two D9 goldens (`filleted_hole_three_arcs`, `filleted_hole_five_arcs`) are red on this head and held for re-baselining until then; say whether their move is the one the PR body claims.

## Claims to falsify

1. **One minimum.** `MAX_ANGULAR_STEP` is read in `turn_step` and nowhere else that computes a step or a count; no step function, lattice, chord count or reader caps by π/4, by 9π/32 or by any other constant fraction of a turn. Find a second cap, a surviving π/4 in arithmetic (not prose), or a count of an angular window that does not pass through `turn_step`. The unit adds a gate for this, `scripts/gates/angular-cap-one-home.sh` (grep-shaped; its header names its blind spot, the value written without the name): can it go red, what can it not see, and is there a second cap in the tree it cannot see?
2. **The step functions are their theorems.** With the cap gone from inside them, each returns a step under which the chordal bound holds for every window, wide ones included: the sagitta step up to a whole turn, the torus, spindle, sphere, cone, ellipse and spiric steps. A bound that held only because the step was at most π/4 is a MAJOR: read `cert.rs` and the step derivations bound by bound, and build bodies whose faces span more than a quarter turn at a δ where the cap, not the theorem, sizes them (a coarse δ against a small radius) and measure the deviation against δ.
3. **Nothing sound refuses and nothing over δ is emitted.** No body that meshes on the base refuses, hangs or exceeds δ on the head. Probe through the public doors: cylinders, cones to the apex, spheres, tori, spindles, fillets, booleans, at δ from far above the feature to far below, whole, half, quarter and odd turns.
4. **A poisoned step refuses.** A NaN, negative or −0 step refuses typed before the minimum (`f64::min` would answer the cap for a NaN); `+∞` is the vacuous step and counts by the cap alone; a NaN target cannot reach a count. Find a path where a NaN step becomes the cap silently.
5. **The count is alike across a fraction of a turn.** A window of a whole N-th of a turn read exactly, a few ulps long or short, or 1e-9 off, takes the same count. The pins claim it for 2, 4 and 8 pieces. Is the margin (1/9 of a piece) what the code gives at every N-th, and is there a window bodies are commonly built with (a sixth, a twelfth, a third of a turn; 2π/5) that the new cap now puts ON a count's edge where π/4 did not? Enumerate the fractions k/m of a turn for small m and say where each sits.
6. **The asked step, not the realized width.** No count or step on any lane is derived from a realized column, row or chord width. The PR lists the places it swept; find one it missed (the cone and sphere rows' lever times column, `lattice_steps`, `rows_at_steps`, `repeat_columns`, the chord schedule's per-piece sides).
7. **What moved, and whether the new value is right.** Every moved row is listed with its cause: the needle funnel `[554, 420] → [554, 358]`, the two D9 goldens, the one-slit band rows renamed and re-pinned (rows equal the slit's chords). For each, derive the new count yourself. A count that GREW anywhere is a finding.
8. **The rows can go red.** Mutants: the cap back at π/4; the cap at turn/8 exactly by another spelling; the cap applied inside one step function again; the minimum before the NaN refusal; the realized column fed to the cone's row step; `floor` or `round` for `ceil`. Which rows go red under each, and is any survived?
9. **What rests on eight.** The constant's doc lists what on this tree needs at least so many pieces a turn (the walk's unwrapping by nearest copy, the pole guard, the certificates' premises). Is the list complete and is each entry's stated need right? This feeds a filed question (how few pieces a turn can be allowed), so a wrong entry matters.
10. **The docs say what the code does**, and no more: `sizing.rs`'s docs, the item, the PR's text, and the prose re-worded in other crates (viewer, geom-core, cert.rs). The README's `[mesh.sizing]` text is on the base branch, not this unit: say if the code contradicts a sentence of it.
11. **Anything not named above.** The claims are the dispatcher's guess at where the risk is.

Style-lane emphasis: Q1 (the unit exists to make one cap of seven: check it did not leave or mint another, and that `turn_step` / `turn_count` / `chords`' own count are not three spellings of one rule beyond what `work/tesslane/chords-axis-count-and-sizings-ceil-count-are-two-spellings-of-one-count.md` already files), Q3 (claim 8), Q4 (who cited "π/4", "an eighth of a turn" or "45°" as a premise, in prose and in arithmetic, in every crate and in `tools/`, `demos/`, `benches/`), Q6 (the PR's sweeps: what could their patterns not match).

## How to work

- This container is yours alone; build freely (`-p mesh`; `-p sweep` and the D9 goldens as you need them). Execute wherever a claim can be run: probes, mutants. Say in the report what you executed. Keep your target directory and scratch files outside the checkout. Watch the disk: it is a fixed allowance.
- Foreground rule, both halves: never arm waiters or background chains and never end your turn with a job running; a job that could outlive a 600 s foreground call is launched detached (`setsid`) with output to a file and its PID recorded, then polled in the foreground.
- **Send a MAJOR the moment it is demonstrated**, with the source that shows it, in a message of its own. Aim to report within about 90 minutes, and send a one-line progress note at 45.
- Commit nothing, push nothing, open no pull request and post no GitHub comment. If you write a test worth keeping, give it in the report. `gh` porcelain is refused here; use `gh api` REST for the check runs.
- **Your report does not name your model or vendor**, and neither does anything else you write. No email addresses or personal identifiers.

## Report

Send your report to the orchestrator with the `send_message` tool of the claude-code-remote server (load it with ToolSearch if it is deferred), `session_id` `session_01BJC3B1cF4p5C8uaoTcK91p`, then end your turn. The report, at most 120 lines (two messages if it does not fit one):

- **Verdict**, one of: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- **Each claim**: held / falsified / corrected, with what you ran.
- **Findings** as MAJOR / MINOR / NOTE, each with file and name (a line may ride along), each marked DEMONSTRATED (a red probe, a mutant gone red, a measured wrong value) or BY-INSPECTION.
- **`## Style`**: per `reviewer-style-lane.md` §3, every finding with `sure` / `likely` / `unsure`, no proposed fixes, and the list of questions you actually exercised.
- What you executed, and what you read only.
