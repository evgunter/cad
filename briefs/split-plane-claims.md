(ONEROUND orchestrator) You are the IMPLEMENTER of the unit U2a, a face against the split plane is in-plane by an `AllZero` or clear by a `SomeNonzero`, in `evgunter/cad`, on Opus. Work against `oneround/ev-definite-sign` (PR 7948's approved text, not main) at `c7a0fd77a33` or later: branch `oneround/split-plane-claims` from it; interim pushes go to `oneround/split-plane-claims-wip`; one push per pass to `oneround/split-plane-claims`. Open the PR into `oneround/ev-definite-sign` when the work is done, unless the tier line below says otherwise.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding; in particular, never arm waiters or background chains for your own builds or tests, and launch any job that can outlive a 600 s foreground call `setsid`-detached, then poll it in the foreground; a harness-reaped background job is indistinguishable from a completed one); `work/README.md`; `crates/geom-core/README.md`'s "Float rounding" and the consumed-extent bullet on your base; `crates/geom-brep/src/claim*` and `extent` (the claim types and their two doors, PR 9004); the parent row `work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`.

THE SPEC is §3.2 of the re-scoping report: `git fetch origin oneround/dsu-rescope && git show FETCH_HEAD:scoping/definite-sign-2026-12-18.md`. Read §1 (facts that bear on every unit) and §3.2 in full; they are your spec, as the unit's row `work/oneround/a-face-against-the-split-plane-is-in-plane-allzero-or-clear-somenonzero.md` (on `oneround/orchestrator`, arriving on main with the tracker) copies. The spec's figures and smallest bodies are the scoper's reading, not measurements; nothing in it was run.

The face-region helper `topo/src/face_reach.rs` is also being built by the face-pair-door unit (`oneround/face-pair-door`) in parallel: build it as the spec names it, and whichever lands second deletes its copy; do not read the other lane's branch to copy from it. `join::ruling_pairs` is PR 9031's; do not touch it.

THE PAIRING DIRECTION IS RE-POSED (added 2026-12-19, after the design fork on the definite-sign scoping's sine question). Claims only stands for the geometry, as §3.2 says. One more change is owed at the site:
- `join::line_pairs` keys each crossing along `d̂`, the normalised `n_face × n_plane`.
- The crossings are stored vertices: an ON vertex (decided `Sign::Zero` against the split plane) is reused unmoved. So a crossing can stand up to ε off each plane, about ε/|d| across the line ℓ, in the face's plane.
- The f64 cross product of two near-parallel unit normals cancels, so `d̂` turns by δ ≈ u/|d|. A key then moves by up to (ε/|d|)·δ.
- A gap decided past Kε can therefore flip where |d| < √(4u/K), about 7e-9. ε cancels out of that bound, and admission does not reach it: a `SomeNonzero` admits |d| down to about Kε/D.
- Two independent probes (f64 against exact rationals, 3,000 pairs at each |d|, ε 1e-12): the f64 `d̂` reversed about half of the pairs at |d| 1e-9 to 1e-11, and none from 1e-8 up. A compensated cross product reversed none at any |d|.
- Today's `|d|·spread` read passes the same faces, so this is a silent wrong pairing on main, not something your unit opens.

What you build:
- Compute `d` as an error-free (compensated, fma) difference of products. This is the re-posing bullet's own case on your base: "A formula that loses digits where its result is decided is re-posed", whose marker list includes an error-free transformation. Carry its marker.
- Add one row: a face at |d| ≈ 1e-10, crossings 3e-12 to 1e-8 apart, lateral offsets near ε/|d|. It is red on the f64 `d̂` and green re-posed; show the red on the base or by a mutant.

Nothing else at the site changes:
- No reach `R` and no in-band refusal for this. The pole clause applies only where no re-posing removes the loss, and here one does.
- §3.2's spread-budget mutant stays a mutant.
- Name the re-posing as its own decision in the PR body.

STANDING RULES OF THIS TRACK. Nothing at `f64` holds, combines or decides a rounding bound (Ev, PR 8299; "Float rounding"). No door is added to `geom_core::running`, and no formula is moved into one. A claim is made only by the claim doors. Where a ratified sentence cannot be turned into an instruction, stop and tell me; do not choose.

NEWLY REFUSING CLASSES. The spec names classes that may newly refuse. Before you push the PR branch, send me each class that newly refuses (or answers differently) with its count at ε 1e-9, 1e-12 and 1e-6, base against head, and the smallest body that shows it; a class of geometry someone is likely to write naturally goes to Ev before the unit lands (Ev, PR 8299). Wait for my answer on those before the PR push.

REPORT. Your PR body carries: what was built, per site; the tallies by outcome, base against head, at the three ε; every decision that moved, classed; the mutants and the rows that kill them; deviations from the spec, each named; and what you ran locally (the workspace suite at profile ci, the gates, clippy with CI's flags, the slow rows of the files you edit). Send me at most 50 lines when you push: the branch, the sha, the newly refusing classes, and the checks.

**Tier:** single FULL review on Fable.
