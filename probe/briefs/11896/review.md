You are a REVIEWER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You review ONE unit, PR 11896, at the FROZEN HEAD `5a7becb0bcfd41ed287ffebec4bd86ea45bfde39`. Your diff is `git diff $(git merge-base origin/main <head>) <head>`. A later commit on the branch touches only `work/`.

This is a FULL review: claims to falsify, and the style lane beside them.

**The setting.** The kernel certifies a document over a box of its parameters. `Sym<Interval>` carries an expression beside each enclosure, and the symbolic tier (`crates/geom-core/src/sym/`) proves that a margin is identically zero by rewriting its form. A rewrite that is false at one member of a box where the expression has a value is a **false certificate** in every document that reaches it, and nothing downstream would notice. That is the risk. The tier reads no sign and no value off the box: a fact reaches it by how a construction spells its expression.

## Read first, in full

- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`: binding, the second half of this review. Your report names which of its questions you exercised, and puts `sure`, `likely` or `unsure` on every finding.
- `docs/prompts/implementer-discipline.md`: what the author was bound by.
- The PR's body and comments (`gh api repos/evgunter/cad/pulls/11896`, `.../issues/11896/comments`).
- `crates/geom-core/src/sym/trig.rs` and `turn.rs` whole; `sym/manifest.rs`; in `sym.rs` the module docs, `SymRules`, `SymRetry`, `combine`, and the clauses of the zero test; `Real::direction_angle` in `real.rs`; `crates/geom/src/azimuth.rs`; `docs/ERROR-DESIGN.md` E6 and E12.
- The tracker rows that the PR edits, with their "What is owed".

This brief and the body are both hypotheses. Correcting either is a finding.

## Claims to falsify

1. **Every closed form is true at every member where the angle has a value.** `q·asin X` at `X = ±1`, at and beside 0, for negative `X`, whole multiples, halves and quarters; the even multiple over `2φ` for an `X` non-negative by its form; `k·atan2(Y, X)` in all quadrants, on both axes and across the cut. Write a search of your own whose reference shares nothing with the author's `drawn_term` (more digits than `f64`, or exact rationals under the roots), with operands that hold roots, quotients, a `sin` or `cos` of another parameter, and other inverse functions. Any proof that a member refutes is a MAJOR.
2. **The split of a sum** (`trig::split`, `turn::by_parts`). Its doc says that the closed form holds no `sin` or `cos` atom, so the product rewrite does not put the sum together again, and that it ends. `X` may itself hold such an atom. Does it still end, at what cost, and is what it gives right? Several arcsine terms, one of them twice, an arcsine beside an `atan`'s multiple, a rational turn beside both, the sign normalised.
3. **The premise of a direction's angle.** It folds where `X² + Y²` is positive by its form, and `direction_angle` writes `atan2(y/ρ, x/ρ)`, whose square is 1 by its form at the origin too, where it has no value. Who takes a proof of such an expression without first asking whether it has one? Look at every door that reads `proves_zero`, at `min`, `max`, `select` and `abs` that take an arm by it, and at the replay of an expression at another scalar (`Posed::number`). Find a box that holds the origin, or a member there, and certifies.
4. **`atan2(Y, 0) = ±π/2`** for a `Y` positive or negative by its form: every way a form is called positive (`manifest::positive`), at a member where the operand has no value or is zero.
5. **`azimuth_at`**: the number is unchanged, bit for bit, at `f64`, `Interval` and `Dual`, for every input that a caller can give. A side that was decided implies a length at every member of the box, in both windows.
6. **Nothing that main proves is lost.** The folds run in the first attempt and in the one at a wider ring, and not in the two that keep atoms. Draw identities that main proves in one attempt, with an arcsine or an `atan2` in them and forms near the budget, and ask both trees. A closed form that is too long for the budget must leave the atom as it was.
7. **What the folds cost.** 21 of 162 operations that main refuses give no answer here (time or memory). The author puts all of them in one walk, `cross::place_by_runs` and `carrier_distance::between_ends`. Take two of them and two poses of your own (a ball or a rod across a tube, a rounded corner), and say whether anything else grows. Is there a document that main certifies and that this head does not finish?
8. **Box against members.** Whole decision records and outcomes, a box against its corners, middle and random members, on the sunk ball and the flared rod and on two documents of your own. A box that closes with a member that says otherwise is a MAJOR.
9. **The rows can fail**: four mutants: one in the arcsine's halves, one in `split`, one in a direction's premise, one of your own. Say which rows catch each.
10. **It holds on today's main.** Merge `origin/main` in a scratch worktree, compile geom-core, geom, geom-brep, topo and editor-core with their tests, and run the PR's rows there.

**Weigh in the style lane:** Q1 (one identity stated in one place: rule D, rule H and the split), Q4 (docs elsewhere that say what the tier does not fold), Q7 (a dial that exists for a cost: is `trig_of_asin` a question or a patch), Q8.

## How to work

- `git fetch --unshallow origin` if the checkout is shallow. `gh` porcelain does not work here; `gh api` on REST paths does.
- `CARGO_TARGET_DIR` outside the checkout, `CARGO_INCREMENTAL=0`, `RUST_MIN_STACK=8388608`, one build at a time; optimise (`CARGO_PROFILE_DEV_OPT_LEVEL=1`, `CARGO_PROFILE_TEST_OPT_LEVEL=1`) for the hunts and the timings. Prefer the foreground. Never end a turn with a run pending. Put a time and memory limit on any run that may not end.
- What is enough: geom-core's unit tests for `sym`, geom's for `azimuth`, by name; hunts in rows of your own or a small crate outside the workspace; the PR's document rows by name. Don't run whole suites. topo's test binary takes 8 to 13 GB in rustc: one job, no debug info (`CARGO_PROFILE_TEST_DEBUG=0`). Never build sweep's `all` test binary whole.
- Reds that main has too: say so by name, and go on. Search `work/` for a test's name before you call it new.
- Push rows and probes worth keeping to the branch that your session names (never merged), unfinished work too. No Co-Authored-By trailer in a commit, and don't name your model anywhere.
- Comment nowhere on GitHub.

## Report

One message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, at most 150 lines:

- the verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- MAJOR, MINOR and NOTE findings, each DEMONSTRATED or BY-INSPECTION with a confidence;
- deviations from the tracker row, said in the body or silent;
- idiom and structure, test quality (do the tests pin the real contract?), and honesty of docs and comments, each 1 to 5 with one line of evidence;
- a `## Style` section;
- what you ran and what you only read.

If you demonstrate a MAJOR early, send it at once and carry on.
