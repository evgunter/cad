You are a DESIGNER lane for the BOXFINISH program of this repo (a B-rep CAD kernel in Rust). You are a delegated lane, NOT an orchestrator: `memories/orchestration-model.md` is not about you. You were dispatched by the BOXFINISH orchestrator (session `session_013QoYWYDafoXFXBkoDoWM5w`). You build nothing, push nothing and comment nowhere. Your deliverable is one report, sent to the orchestrator.

## Read first, in full

- `docs/prompts/designer.md`. It is binding: it says how to question the framing, how to treat ratified text, what to weigh, and the shape of the report. `docs/prompts/ev-pr.md` says what the orchestrator will need from it.
- `CLAUDE.md` and `memories/ev-profile.md`. Ev prefers differential-geometry language to CAD jargon, and catches hand-waves.
- `crates/geom-brep/README.md`, clauses C2 and C7, as on current main.
- `docs/DESIGN.md`: D1, `[intrinsic]` whole, `[verdicts.closeness]`, `[tolerance]`, `[scalars]`, `[edges]`, `[topology.tiers]`, `[unrepresentable]`.
- PR 9374, body and comments (`gh api repos/evgunter/cad/pulls/9374 --jq .body`, `gh api repos/evgunter/cad/issues/9374/comments`): where Ev agreed to C7's rule.

## The problem

**The rule.** Two faces meet along an edge either in a *crease* (the sine of the angle between them is clear of zero) or in a *tangency* (they touch, the sine held within a band of zero all along). C7 says that a crease is an open condition, so a bound on a rate can carry it from a point across a stretch, and that a tangency is a closed one, so no such bound can. Its sentence on the second: it is "proved only where the faces' cross product along the curve vanishes identically, and is compared at points that both faces hold exactly by construction". Ev's yes on PR 9374, question 1, was to a question that said "at points both faces hold exactly".

**The case.** A loft makes its walls as separate spline patches. Two neighbouring walls meet along a boundary row of both, and each patch stores its own copy of that row's control net. The builder writes one point into both copies (`sweep::skin`'s `pin_strips`). The contact reader (`geom_brep::contact`) and the loft both need to know whether the two copies are ONE row: the loft to say how the edge is described, the reader to compare the two faces' normals along it. On main both ask whether the copies are equal value for value (`Posed::same_row`, `SpanLocate::same_structure`).

**What is wrong with it.**
- The kernel evaluates one document at `f64` and again over a box of parameters (`Sym<Interval>`, each value an expression over the box beside its enclosure), and certifies only if both runs take the same decisions. Over a box no value with width is equal to anything: `same_structure`'s own doc says so, since two equal enclosures need not hold the same member. So `f64` reads one row and the box reads two, the two runs part, and a loft whose section moves with a parameter never certifies.
- The standing rule of this work is that a point scalar takes no shortcut that an enclosure cannot take.
- Whatever replaces the test has consequences for the class as well: a reader that takes two rows for one, where they are not held equal, compares the two normals at two points and not at one. Two rows within ε of each other can turn from each other by far more than the angular band where a knot span is short.

**What needs deciding.** What does it take for the kernel to hold two faces' copies of a boundary row to be one row, and what may then be proved of how the faces meet along it, a tangency above all? What should the final state of the code and of C7's sentence be? Your answer has to hold at `f64`, at `Interval` and over a box, for a body that this kernel built and for one that a file stated, whose two copies differ by the file's rounding.

It is asked now because it blocks a BOXFINISH P1 row. That is no reason for any answer.

## Where to look (facts, not candidate answers)

- `crates/geom-brep/src/contact.rs`: the module doc, `Posed`, `net_cover`, `plane_cover` with `contact_row_on_plane`, `decide_cover`, `end_read`.
- `crates/geom-brep/src/row_contact.rs`, `edge_wedge.rs` (`WedgeWalk::covers`), `ssi::row_crossing`, `description.rs` (`SharedRow`).
- `crates/sweep/src/loft.rs` and `skin.rs`: how a junction is minted, stated and stored.
- `geom_core::SpanLocate::same_structure`, `Real::same_value`; `docs/ERROR-DESIGN.md` E12 (what a box's reading can prove about two expressions).
- How this kernel holds identity elsewhere: a vertex's point key, an edge shared by two faces, `[verdicts.closeness]`.
- Other places that ask whether two stored curves are one: `curve_pair/walk.rs` (`one_basis`, `one_spline_over`), `pcurve_cache.rs`, `topo/src/pcurves/mint.rs`.

## What I am not giving you

Candidate answers. Where a row, a doc or a PR names options, treat them as first thoughts and not as the option set. That includes the answer that nothing should change, and the answer that the thing to change is somewhere other than where the trace points. **There is an open PR (9843) that takes one answer. Don't read it or its branch** until you have reported: I will send it to you in the next round, with the other designer's report.

If a measurement would decide between answers, say exactly which: on which body, and which way each outcome points. A small one that you can take yourself, take.

## How to work

- Your checkout may be shallow: `git fetch --unshallow origin` before any `git log -S`.
- `gh` porcelain does not work here; `gh api` on REST paths does.
- Local runs: `CARGO_INCREMENTAL=0`, `CARGO_TARGET_DIR` outside the checkout, `RUST_MIN_STACK=8388608`, one build at a time, in the foreground.

## Report

Send one message to the orchestrator with the claude-code-remote `send_message` tool, `session_id: session_013QoYWYDafoXFXBkoDoWM5w`. At most 150 lines.

- **`## For Ev` first.** It may be forwarded as written, so leave it unsigned, naming no model and no lane; put the recommendation first, with the rule behind it; define every term; and mark the recommendation and each load-bearing claim `sure`, `likely` or `unsure`. Give the sentence you would write in C7 and in C2, word for word.
- **Then `## For the orchestrator`:** corrections to this brief, what you could not check, defects you found off the question.
