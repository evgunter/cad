You are a DESIGNER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You build nothing, push nothing and comment nowhere: your deliverable is one report, sent to the orchestrator.

## Read first, in full
- `docs/prompts/designer.md`: binding. It says how to question the framing, how to treat ratified text, what to weigh, and the shape of the report (`## For Ev` first, unsigned; `## For the orchestrator` after; ≤ 150 lines).
- `CLAUDE.md`; `memories/ev-profile.md` (Ev prefers differential-geometry language to CAD jargon, and catches hand-waves).
- `docs/ERROR-DESIGN.md` E6 whole (what a certified leaf claims; the clause on a reader that tries sufficient readings in turn, what it leaves on a node's log, and what an escalation on a log means) and E12 where E6 leans on it; `docs/DESIGN.md` `[verdicts]` (what a reading in band is, and what "meets" means), `[failure.taxonomy]`, `[unrepresentable]`, `[simple.conditioned]`.
- **The tree to read is PR 8457's branch**: `git fetch origin boxfinish/reader-door` and read at `653fe28eb3` or later (the unit is in its fix pass; the fix pass does not change the question). `gh` porcelain does not work here; `gh api repos/evgunter/cad/pulls/8457 --jq .body` gives the PR body.
- The row, on that branch: `work/boxfinish/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`, whole, and in particular "The crossing walk answers over its own in-band readings" and "Measured (the reader door's unit, 2026-12-06)".

## The problem
A document with parameters is driven over a box of parameter values. A leaf of that drive certifies when every decision on its record is definite over the whole box, and bisects when its record holds an escalation (a question that ended unanswered). E6, ratified on PR 7700, says a reader that tries sufficient readings in turn (the side reader: rays on several aims, then a volume) owns its attempts: it records its answer once, and "an attempt, abandoned or answering, leaves no step and no escalation". PR 8457 builds that door (`geom_core::k_stats::read_in_turn`).

One class does not fit, and it was on main before the door: **an attempt that answers although a reading inside its own walk came back undecided.** A ray that passes within the tolerance band of an edge or a vertex records an escalation and is then read as meeting the edge, half a crossing per face, and the ray goes on to answer. The same shape is in the foot's walk, the line-patch and spline-face readers (the sites are listed on the row).

Two things were built and measured:
- Reading E6 so that such an attempt has NOT answered (the door drops it and tries the next): on plain bodies with no box, three f64 results changed, one of them a gate that then accepted a wrong-sense cavity main refuses. Withdrawn.
- What the PR's head does: the answering attempt's escalations are kept on the node beside the answer, as main's did, so the leaf bisects. That departs from E6's sentence as written. With them dropped instead (E6's letter), the tilted cut certifies in 2 leaves where the head takes 4, and 4 where it takes 8.

**What needs deciding: what the final state of the code should be for a reading that comes back undecided inside a walk that then answers.** What that reading is (a question, a fact, a route), what the walk's answer claims at the members of a box when it was read past one, what a leaf holding one should do and why, what E6 should say, and whether the door's two conditions are the right two. Say what the issue is evidence of before you say what to do about it.

## Where to look (facts, not candidate answers)
- `k_stats::read_in_turn` and its doc on the PR's head; `topo/src/side_reader.rs` whole; the sites the row lists: `solid_contain` `edge_meets` and `vertex`, `solid_contain::curved_edges` `passes` and `fold`, `geom::curves::on_carrier` `walk_kept`, `curve_face::line_patch` `within`, `curve_face::spline_face` `isolate`; `ray_walk`.
- The row's own framing of the question, at its end, is its lane's: a hypothesis. So is the sentence there that "a reading in band of an edge wholly over the box is a definite meets by `[verdicts]`": check it against `[verdicts]` and against what the half-crossing rule is for.
- The three f64 behaviours of the withdrawn rule, named on the row with their tests: what each says about what the caught reading was doing.
- The counts on the row (which predicates' readings are answered past, over editor-core's suite) and which of them are choices and which checks (`k_stats::Role`).
- Ev on the door, for provenance: PR 7700's thread (`gh api repos/evgunter/cad/issues/7700/comments --jq '.[] | select(.user.login=="evgunter") | .body'`), and whether E6's sentence is Ev's wording or agent-written text Ev approved (`git log --all -S'abandoned or answering' -- docs/ERROR-DESIGN.md`; a shallow clone answers nothing, so fetch more history first).
- An open `[ev]` PR on E6's neighbouring clause, for awareness only: PR 9088 (what a leaf that parts with no decision turned says).

Check the premise before you build on it. In particular: is "answers over a caught reading" one phenomenon across the listed sites or several; and is the half-crossing reading a decision the walk made, or a fact about the ray.

## What I am not giving you
Candidate answers. The options are yours to find, including that E6 is right as written and the walks are wrong, or the reverse, or that neither is the right thing to want. If a measurement would decide between answers, say exactly which, on which documents, and which way each outcome points: a probe lane can run it.

## Report
One message to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, and printed as your final message. `## For Ev` first, forwarded as written, so: unsigned, naming no model and no lane; the recommendation first; every term defined; `sure` / `likely` / `unsure` on the recommendation and on each load-bearing claim. Then `## For the orchestrator`. ≤ 150 lines in all. If the brief is too thin to design from, return early with your questions.
