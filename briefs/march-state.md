(ONEROUND orchestrator) You are the IMPLEMENTER of the unit U15, the march keeps a state within ε, refuses on its residual's arm, and lands with its door's re-posing, in `evgunter/cad`, on Opus. Work against `main` at `09d0cba2895` or later: branch `oneround/march-state` from it. Interim pushes go to `oneround/march-state-wip`; one push per pass goes to `oneround/march-state`. Open the PR into `main` when the work is done.

READ FIRST, in full:
- `CLAUDE.md`.
- `docs/prompts/implementer-discipline.md`. It is binding; in particular, never arm waiters or background chains for your own builds or tests. Launch any job that can outlive a 600 s foreground call `setsid`-detached, then poll it in the foreground: a harness-reaped background job is indistinguishable from a completed one.
- `work/README.md`.
- `crates/geom-core/README.md`'s "Float rounding", above all "Where an iteration stops".
- DESIGN.md's `[tolerance.recourse]` (iv), the paragraph "An approximation that stops short of its target … is read by the value it stopped at".
- The parent row `work/oneround/site-rounding-charges-owed-a-re-posing.md`.
- `crates/geom-brep/src/stopped_foot.rs` (PR 9446, merged today: the projectors' one door, which reads a run's best iterate) and its README section, if any. That door is the nearest precedent for this unit; reuse its shape where the march's state is the same kind of thing, and say where it is not.

THE SPEC is the unit's row, `work/oneround/the-march-keeps-a-state-within-eps-and-lands-with-its-doors-re-posing.md` (on `oneround/orchestrator`: `git fetch origin oneround/orchestrator && git show FETCH_HEAD:work/oneround/the-march-keeps-a-state-within-eps-and-lands-with-its-doors-re-posing.md`).
- The row is the state three designers agreed in ten rounds, on which Ev answered PR 9022 (merged 2026-12-15).
- The rounds are on `analysis/design-fork/where-an-iteration-stops-at-the-spacing-of-floats`, under `analysis/design-fork/where-an-iteration-stops-at-the-spacing-of-floats/`. Read round 10 and the draw's last section for the agreed state and its measurements. The designers' figures (seven pairs at 300 to 900 m, the stall at 0.5 to 4.4 times the least ε) are theirs; re-measure what you lean on.

WHAT YOU BUILD, per the row:
- **The settle.** Newton keeps its lowest-residual state and stops at 1% of ε, on a stall (two rounds with no improvement), or at its cap of 8. A state is kept when its residual is within ε.
- **The refusal.** A state not kept refuses carrying its residual: undecided up to Kε, sign-certain past it. A caller such as the slab bisection reads only a sign-certain miss as "outside".
- **The deletions** the row lists: `Readout`, the two `SSI_*_NOISE_ULPS`, `SSI_SETTLE_MAX`, the refusal before marching, `SettlingUnresolvable`, and the `DOMAIN_SCALE` and `PARTNER_SCALE` endings.
- **The door's re-posing, in the same unit** (Ev on PR 8299: a charge goes with its site's re-posing). A far-placed piece is read about a point of its own, by exact subtraction, in the march's residuals and in the certificate's readings. Landed without it, seven in-box rows near the least ε trade an instant refusal for a slow undecided one. Do not land the settle without it.
- **The five endings** of `SsiError::end` that stand sign-certain with no value read (`StepRefinementFailed`, `EndNotOnLocus`, `CrossingUnmatched`, `MarchShortOfFit`, the `Fit(..)` arms). Each carries the value it stopped at and stands on its band arm, per `[tolerance.recourse]` (iv).

THE DESIGNERS DID NOT CHECK three things; you do, and report each:
1. whether any door past a build runs a march;
2. whether the three endings that are not settles are ever rightly definite;
3. the door's re-posing as a whole: it was argued and measured in parts, never built.

If (2) turns up an ending that is rightly definite, or (3) a re-posing the row's sentence cannot carry, stop and tell me; do not choose.

THE ADMISSION FLOOR. The floor unit (PR 9580's decision: a distance budget at the session box's diagonal, 32·u·D as today's means, an interval test per family) is building on `oneround/ev-admission-floor` and has not landed. Until it lands, no unit deletes a charge whose chain is not shown, by its family's interval test, to fit under 32·u·D. The two noise-ULP constants are such charges.
- Build on main now.
- Show the march residual's chain fits, by its family's interval test: the floor unit's test where it has landed, else the same test written against PR 9580's text.
- Your PR merges after the floor unit lands; merge main into yours then.
- Do not read the floor lane's branch to copy from it; read PR 9580's text.

SHARED GROUND. SSIARITH and SSIEDGE work in `ssi.rs` and `ssi/`:
- PR 9541 edits `ssi/one_arc.rs` and `ssi/one_arc/fold.rs`; do not touch those files.
- `work/ssiarith/limb-three-names-an-undecided-one-arc-walk-by-a-nan-margin.md` is in review.
- Merge main often.

STANDING RULES OF THIS TRACK. Nothing at `f64` holds, combines or decides a rounding bound (Ev, PR 8299; "Float rounding"). No door is added to `geom_core::running`, and no formula is moved into one. A count of float spacings standing for a computation's error is an estimate, which no site holds ("Where an iteration stops"). Where a ratified sentence cannot be turned into an instruction, stop and tell me; do not choose.

NEWLY REFUSING CLASSES. Count, base against head, per decision and per ending at ε 1e-9, 1e-12 and 1e-6, on geom-brep, topo, sweep, step-import and editor-core, with the committed meter. Before you push the PR branch, send me:
- each class that newly refuses or answers differently, with its count at each ε and the smallest body that shows it;
- the seven in-box rows near the least ε, with how each reads on base and on head.

A class of geometry someone is likely to write naturally goes to Ev before the unit lands (Ev, PR 8299). Wait for my answer on those before the PR push.

MUTANTS, each red at the three ε:
- the settle keeping its last state, not its lowest;
- a state kept on a residual within Kε, not ε;
- a sign-certain refusal read below Kε;
- the re-posing dropped (world coordinates restored) on one of the seven rows;
- one of the five endings left sign-certain with no value.

REPORT. Your PR body carries:
- what was built, per site;
- the tallies by outcome, base against head, at the three ε;
- every decision that moved, classed;
- the three unchecked questions, answered;
- the mutants and the rows that kill them;
- deviations from the spec, each named;
- what you ran locally: the workspace suite at profile ci, the gates, clippy with CI's flags, the slow rows of the files you edit, and the tools and python suites if a public signature moves.

When you push, send me at most 50 lines: the branch, the sha, the newly refusing classes, and the checks.

**Tier:** H; a dual review under `docs/SECOND-REVIEWER-PROTOCOL.md`.
