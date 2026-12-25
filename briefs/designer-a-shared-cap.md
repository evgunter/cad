# Designer brief: what a bound on work belongs to

Read `docs/prompts/designer.md` in full first; it binds you. This brief states a problem and not its answers. Work read-only: do not push or comment anywhere, and do not read any branch under `analysis/`. Main is `origin/main`. Another designer is at work on the same question, and other agents share the machine. A measurement that would decide something goes in your report by name, unless it is a quick one that you can run without a build of the workspace.

## What happened

The kernel's searches stop after a fixed amount of work. DESIGN `[failure]` ("A cap decides whether there is an answer, never which") says what such a stop is: a typed refusal that names the cap, and never a different answer. Each cap is a constant of its own question today, times one work factor that a call states (`crates/geom-core/src/work.rs`: `Cap`, `WorkAllowance`, `Allowed`, `Counter`, `RanOut`, `WorkNeed`).

When Ev approved that on PR 10010, the PR had given one reason against letting questions draw on a common amount. Ev answered it, and these words are Ev's:

- "the factor makes sense, but i'd like to note that a shared pool is fine and may be better; it's totally legitimate for whether a face runs out of budget to depend on how much budget was used before it started (since, per 2, it doesn't affect geometry)"

DESIGN took the permission: "questions may draw on one shared cap". Nobody has weighed whether they should. It was left until the bounds had been listed and read, which they now are, in all but a few crates. It wants an answer now, because the next units hand the allowance from the public calls down to nearly every cap, through several hundred signatures, and what is handed down is what this question decides.

## The question

What does a bound on work belong to: the question that spends it, the operation, the call, something else? What is it for, and whom does it protect from what? What should be true of the kernel, and of what a caller states and is told, once that is settled?

It is open whether anything should change.

## Evidence

- **The tracker row:** `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`, whole. It has what was decided and by whom, the list of bounds and what each one does when it is spent, how close each came to its cap over the suites ("How close each cap came"), how far the allowance would travel ("For unit 6"), and unit 7, which is what an evaluation reports of the work it needed. Its numbered item 8 is the row author's sketch of this question, and was not decided.
- **The code:** `work.rs` as above; `crates/geom-core/src/descent.rs` (`Capped`) and `bisect.rs` (`Budget`); the one question whose caps read the factor today, the offset surface's fit (`crates/geom-brep/src/offset_fit.rs`), and the way from `EvalOptions` in `crates/editor-core/src/eval/mod.rs` down to it; `ReachedCap` and `needed_work_factor` in `crates/pncad-py/src/py/`.
- **Budgets that a caller states already:** DESIGN `[tolerance.measure]`; the drive's (`crates/editor-core/src/drive.rs`); the clearance walk's `Budgets`.
- **Where work is shared or skipped:** what an evaluation takes from its cache (`crates/editor-core/src/eval/`), what runs in parallel, DESIGN `[determinism]`, and DESIGN's rule on edits (an edit costs what it changes).
- **Ratified text on the ground:** DESIGN `[failure]`, `[failure.taxonomy]` row 6, `[tolerance.recourse]`, `[tolerance.measure]`, `[determinism]`.
- **What a user meets:** PR 10010's thread, with Ev's four answers, and PR 8918's, where Ev asked for caps that can be configured. Find a wait or a refusal that a person has met, if the tracker has one.

## What the orchestrator needs back

The report that `docs/prompts/designer.md` section 5 asks for, and also:

- what a caller states, what a refusal says and what an evaluation reports in your final state, each worked through on one body with two hard faces;
- the types and signatures that the next units would hand down, as code;
- which ratified text changes, in the words that you would put there;
- what Ev has to decide, as against what already follows from what Ev has said. If nothing is left for Ev, say so.

First line: `DESIGN: what a bound on work belongs to`. Name no model in the report. Your final message is the report, whole. Then stop: I may come back with another round.
