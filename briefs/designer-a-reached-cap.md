# Designer brief: what a reached cap is, and how the kernel says it

Read `docs/prompts/designer.md` in full first; it binds you. This brief states a problem and not its answers. Work read-only: do not push or comment anywhere. The tree is `/home/user/cad`, main is `origin/main` (fetch first). A measurement that would decide something goes in your report by name, unless it is a quick one that you can run.

## What happened

Many loops in the kernel stop after a fixed amount of work: a bisection's pieces, a march's steps, a search's doublings and halvings, a refinement's knots, a walk's depth. When one stops that way, the kernel has not found an answer and has not shown that there is none. What it then says differs from site to site. Some say that the kernel has no way through yet. Some say that the question is unresolved. Some blame the edge or the operand. Some return another ladder rung's words.

On PR 8918, an agent proposed that a curve's image whose refinement ran out should "end as not yet". Ev answered there, and these words are Ev's:

- "is this a 'prevent running forever' kind of cap or something else?"
- "what do you mean by 'end as not yet'? i don't want it to panic because it will always be possible to have something complex enough that it exceededs iteration caps (and also the caps should eventually be configurable). we should have a consistent way to indicate typed failures because of hitting a cap, though"

`work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md` records what was decided. Its "What is owed" section is the row author's sketch, and was not decided.

## The question

What does it mean, in this kernel, that a loop stopped at its cap? Who is told, what are they told, and what can they do about it? What should be true of the code once that is settled, so that the next loop somebody writes says it the same way?

The class is in scope and not one site. If the class is really several things under one word, say which, and what separates them.

## Evidence

- **The sites.** `grep -rnE "const [A-Z_]*(BUDGET|ROUNDS|CAP|STEPS|MAX_|DOUBLINGS|HALVINGS|SPANS|PIECES|DEPTH)" crates/*/src` finds about eighty. Follow a good sample from the constant to the sentence that a person reads. Some that differ: `carrier_image.rs` (`IMAGE_ROUNDS`, `IMAGE_KNOTS`), `curve_face/carrier_distance.rs` (`RUN_BUDGET`), `curve_face/composite/walk.rs` (`outward`), `ssi.rs` and `ssi/exhaust.rs` (`SSI_MAX_STEPS`, `SSI_MAX_CELLS`), `props/quad/trimmed.rs` (`TRIM_IMAGE_SPANS`), `curve_pair/polish.rs`, `chart_singularity.rs`, `piece.rs` (`HALVINGS`), and `editor-core`'s `drive.rs`.
- **How a refusal ends today:** `crates/geom-core/src/ladder.rs` (`Refusal`, `Ending`), `crates/geom-brep/src/recourse.rs`, `crates/geom-core/src/bisect.rs`, and the page "The recourse rules at each door" in `crates/geom-core/README.md`.
- **The budget a caller states today:** DESIGN `[tolerance.measure]`, and the options a drive takes.
- **Ratified text on the ground:** DESIGN `[failure]`, `[failure.taxonomy]`, `[tolerance.recourse]`, `[determinism]`; and the *Not yet* in `crates/geom-brep/README.md` that cites this row.
- **Rows that bear on it:** `work/boxfinish/a-budget-refusal-drops-the-node-it-stopped-on.md`, `work/certread/a-gate-rejection-of-a-decided-enclosure-bisects-to-budget.md`, `work/ssiedge/plane-nurbs-certificate-bound-does-not-refine-with-eps.md`. Find others.

## What the orchestrator needs back

The report that `docs/prompts/designer.md` section 5 asks for, sent to me with `send_message`, and also:

- which ratified text changes, in the words you would put there;
- which of the sites are not caps in your sense, and what they are;
- what Ev has to decide, as against what already follows from what Ev has said.

Name no model in the report. Then stop: I may come back with another round.
