You are a DESIGNER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You build nothing, push nothing and comment nowhere: your deliverable is one report, sent to the orchestrator.

## Read first, in full
- `docs/prompts/designer.md`: binding. It says how to question the framing, how to treat ratified text, what to weigh, and the shape of the report (`## For Ev` first, unsigned; `## For the orchestrator` after; ≤ 150 lines).
- `CLAUDE.md`; `memories/ev-profile.md` (Ev prefers differential-geometry language to CAD jargon, and catches hand-waves).
- `docs/ERROR-DESIGN.md` E6 (what a certified leaf of a parameter box claims) and E12 whole (the symbolic tier: what is proven by form, what is not, the alternatives it rejected and why, the affine scalar among them); `docs/DESIGN.md` `[scalars]`, `[unrepresentable]`, `[simple.conditioned]`, `[simple.checks]`, `[intrinsic.contingent]`, `[failure.taxonomy]`; `crates/geom-core/README.md` DL5.2 (places).
- The row this weighing belongs to, on `origin/boxfinish/orchestrator`: `work/boxfinish/an-interval-over-a-box-covers-far-more-than-the-configurations-a-document-reaches.md`.

## The problem
The owner asked it, on two pull requests that each ask them to approve a mechanism:

- On PR 7835 (which asks to let one reader take a fixed "place" off values held at the box scalar, so that its ray is one line for every member of a parameter box): *"is this an instance of the really general issue of 'the support given by Interval can be way bigger than the configuration space that's actually reachable'? because if so, i don't know if we should be adding a fix that only works for this one case"*.
- On PR 7852 (which asks to let a decision over a box read its margin from the expression's normal form as well as from the computed value): *"yes, assuming that there's not a better way to do the information flow there"*.

So: a document with parameters is driven over a box of parameter values. At the box scalars every value is an enclosure, and two values that move together with one parameter are enclosed as if they were unrelated. The set the enclosures describe (their product) is far larger than the set of configurations the document can actually take (the image of the box). A reading that combines such values comes out as wide as the box where, member by member, it is narrow or exact; decisions then read no sign, leaves bisect to no answer, and certificates are not issued for boxes where every member agrees.

This program has met that in many places and has answered it place by place. **What needs deciding: what the kernel's answer to this should be.** Is there one thing wrong, of which the cases below are instances, or several different things that only look alike? For whatever you find: what should the final state of the code be, and which of the mechanisms that exist or are proposed belong in it, which are special cases of something else, and which should not be built or should be taken out?

## Where to look (facts, not candidate answers)
Read the PR bodies with `gh api repos/evgunter/cad/pulls/<n> --jq .body` and their threads with `gh api repos/evgunter/cad/issues/<n>/comments` (`gh` porcelain does not work here; `gh api` does). Read each as its author's account, a hypothesis.
- **PR 7852** and `work/boxfinish/a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice.md`: the margins whose parameter cancels; what was measured (which leaves newly certify, the member rebuilds, the certified mass), and what was tried and rejected on the way. Its two designers' rounds and the measurement summaries are on `origin/boxfinish/briefs` under `probe/briefs/fork-definite-margin/`.
- **PR 7835**, its unit's draft **PR 7848**, and `work/boxfinish/the-side-readers-ray-rides-the-body-it-reads-over-a-box.md`: the side reader's ray. Rounds under `probe/briefs/fork-side-reading/` on the briefs branch.
- **PR 7724** (`boxfinish/wall-roots`): a wall crossing's quadratic about the nearest point; offsets read twice; `Real::meet_readings`; the row it files for about 25 more twice-read offsets (on that PR's branch, `work/boxfinish/an-offset-read-twice-…`).
- **PR 7686 and PR 7370** (merged): the radius gap `norm − radius` and its spellings at three scalars; `work/boxfinish/no-one-spelling-of-the-radius-gap-is-tight-at-every-scalar.md`.
- `work/boxfinish/the-foots-gap-climbs-the-ladder-where-its-clearance-already-decides-the-point-off.md`: a foot's parameter, found by a numerical polish, is an opaque atom at the symbolic scalar.
- `work/boxfinish/three-values-read-wide-over-a-box-make-half-the-tour-drives-undecided-asks.md`; `work/boxfinish/the-box-lane-escalates-at-the-nominal-point-where-f64-decides.md`; and `work/boxfinish/log.md` from 2026-11-24 on (the measurements M11 to M21: where the tour's drives and the editor's test drives spend their undecided asks and their time).
- The code: `geom-core`'s scalars (`Interval`, `Sym`, `Dual`), the decide path (`predicate.rs`, `sym.rs`, `sym/`), and one or two of the readers above, enough to say what a value at a box scalar IS and what information about how it was made survives to the place a decision is taken.

Check the premise before you build on it. In particular: is "the same parameter enters twice" one phenomenon across these cases; what does each existing mechanism actually recover and what can it not; and is there a case above that no mechanism you would recommend reaches.

## What I am not giving you
Candidate answers. The options are yours to find, including that nothing general should be built, or that the right answer is one this program has already rejected (say then what the rejection missed, and check who wrote it and on what evidence: `git log --all -S'<short phrase>' -- <file>`).

If a measurement would decide between answers, say exactly which, on which documents, and which way each outcome points: a probe lane can run it.

## Report
One message to the orchestrator with the `send_message` tool of the claude-code-remote MCP server (load it with ToolSearch if it is not listed), `session_id: session_013QoYWYDafoXFXBkoDoWM5w`, and printed as your final message. `## For Ev` first, forwarded as written, so: unsigned, naming no model and no lane; the recommendation first; every term defined; `sure` / `likely` / `unsure` on the recommendation and on each load-bearing claim. Then `## For the orchestrator`. ≤ 150 lines in all. If the brief is too thin to design from, return early with your questions.
