You are a DESIGNER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You build nothing, push nothing and comment nowhere: your deliverable is one report, sent to the orchestrator.

## Read first, in full
- `docs/prompts/designer.md`: binding. It says how to question the framing, how to treat ratified text, what to weigh, and the shape of the report (`## For Ev` first, unsigned; `## For the orchestrator` after; ≤ 150 lines).
- `CLAUDE.md`; `memories/ev-profile.md` (Ev prefers differential-geometry language to CAD jargon, and catches hand-waves).
- `docs/DUAL-DESIGN.md` whole (DL1 to the end: what a value at the `Dual` scalar is, and DL3, "A Dual evaluation does not run certified gates"); `docs/DESIGN.md` `[scalars]`, `[unrepresentable]` (a signature is a claim: one sentence per admitted scalar), `[simple.checks]`, `[failure.taxonomy]`, `[intrinsic.contingent]`; `crates/topo/README.md` "The body, its operators and its tiers" (what tier 2 and tier 3 of a finish check, and what a finished body's type promises its consumers); `docs/ERROR-DESIGN.md` E6 (what a leaf of a parameter box claims, and which lane certifies it).
- The row this weighing belongs to: `work/boxfinish/a-replay-finish-admits-a-body-the-builds-own-finish-refuses.md`.

## The problem
A body is *finished* by `topo::finish`, and the type it returns is what every consumer (a Boolean, a blend, a shell, an export) takes as its input. At `f64` and at the box scalar a finish runs every tier. At the `Dual` scalar (a value with its derivative along one parameter) the finish returns a `Replay`, and runs tier 2 only (`impl AtRestPolicy for geom_core::Dual<T>` in `crates/topo/src/props.rs`; `Replay` in `crates/topo/src/finish.rs`).

Another program measured this (the row has the reproduction): one structure, a brick with one edge split at its midpoint, is refused by the `f64` finish (tier 3, `JoinableVertexAtRest`) and admitted by the `Dual` finish; a blend then ran on the admitted body and took a branch that no body finished at `f64` can reach. That blend branch has since been deleted by its owner; the finish that admitted the body is unchanged.

So the same type-level word ("finished") is true of different sets of bodies at different scalars, and nothing in the code relates a `Dual` finish to a finish of the same structure by a lane that certifies. **What needs deciding: what a finished body at the `Dual` scalar is, and what its consumers may rely on.** Whatever you find: what should the final state of the code be?

## Where to look (facts, not candidate answers)
- `crates/topo/src/finish.rs` (`Assembled::finish`, `AtRestBody`, `Replay`, `FinishedBody`, `LeafBody`), `crates/topo/src/props.rs` (`AtRestPolicy` and its implementations: read what each scalar's policy runs and what its `Finished` type is), `crates/topo/src/validate.rs` (the tiers; `joinable_at_rest_errors`).
- Who makes a `Dual` body today and how: grep the callers that finish at `Dual` in `crates/editor-core`, `crates/sweep`, `crates/topo`, the Python binding and the demos, and say whether each one's structure was first finished by a certifying lane, and whether anything checks that it is the SAME structure.
- Who consumes a `Replay`, and which of them read a property only tier 3 establishes. Check the premise by running, not only by reading: the row's reproduction on today's `origin/main`, and one more check of tier 3 of your choosing.
- DL3's provenance: `git log --all -S'<short phrase>' -- docs/DUAL-DESIGN.md` (your checkout is shallow: `git fetch --unshallow origin` first), and the PR that wrote it: did the owner ask for it in their own words, and what did they ask for.
- The other program's open question, for context only (it is theirs, not yours to answer): `work/strut/blend-tests-same-support-pair-by-face-in-one-place-and-by-surface-in-another.md`.

`gh` porcelain does not work here; `gh api repos/evgunter/cad/pulls/<n> --jq .body` and `gh api repos/evgunter/cad/issues/<n>/comments` do. Read each PR body as its author's account, a hypothesis.

## What I am not giving you
Candidate answers. The row ends with three; treat them as its author's first thoughts, not as the option set. The options are yours to find, including that nothing should change, or that the thing to change is somewhere other than the finish.

If a measurement would decide between answers, say exactly which, on which documents, and which way each outcome points: a probe lane can run it.

## How to work
Local runs, if you make any: `CARGO_INCREMENTAL=0`, `CARGO_TARGET_DIR` outside the checkout, private scratch under `/home/user/designer-scratch/` (never the session scratchpad), foreground only, never end your turn with a job running.

## Report
One message to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, and printed as your final message. `## For Ev` first, forwarded as written, so: unsigned, naming no model and no lane; the recommendation first; every term defined; `sure` / `likely` / `unsure` on the recommendation and on each load-bearing claim. Then `## For the orchestrator`. ≤ 150 lines in all. If the brief is too thin to design from, return early with your questions.
