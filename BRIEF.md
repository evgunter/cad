You review PR 12242 of evgunter/cad (branch shell/keyed-shaft): a shaft with a keyway shells wherever its seam is. One full review: claims to falsify, and style.

FROZEN HEAD: b9e278b6f87d473eb5eac7d37fdca3164e6043ea. Merge base with main: ac5ec1f412a6db2d68f9b7bab11123ef019968e8. If the branch moves, stay on this head.

READ FIRST, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, docs/prompts/implementer-discipline.md (sections 2, 3 and 8 are what you hold the tests to), the module docs of crates/topo/src/cuts.rs and crates/topo/src/offset_axial.rs, the PR's body, comments and threads, and the tracker rows that the diff touches.

BACKGROUND. A round wall is split by seams, which are cuts of the drawing and no edges of the solid. An inset can bring another edge (a keyway's side) over a seam that stood clear of it. The door that moves one chart after another takes such a line of cuts off, moves the rest and lays the line again (`cuts::move_past_cuts`, on main since PR 12190). The PR sends the second door through it too: `offset_charts_together`, for solids whose walls are flats or about one axis.

CLAIMS TO FALSIFY. These are the author's beliefs and mine. Correcting the framing is a finding too.
1. No wrong body. With a line of cuts off and laid again, a cell can be right in place and wrong in what it is said to be. Check volume, tier 3, whether the cavity crosses itself (at f64 nothing asks that), and the map of cells against a drawing of your own.
2. The axial door's own arithmetic is unchanged, and every body that main shells by it still shells to the same bits, with the same map and the same names, at 1e-9, 1e-6 and 1.37e-12.
3. `carried`: the translation of a cut's line is right on a cylinder and on a cone, on either nappe of it, for an outward and an inward move, and where the charts of one solid move by unlike distances. A cut on a cone is no line that a translation carries as a whole: what comes of it?
4. The refusal that a person sees where every turn refuses is the one that they can act on, and it is the one that main gives where nothing helped.
5. `MayTurnOn` answers `NoCut` for `TogetherAxialCorner`, `TogetherAxialEdge` and `TogetherEdgeDisagreement`, since no pose here made a seam refuse with those. Find one.
6. Other shapes: tapered shafts with a keyway, a keyway cut through a step, several solids in one body with only some of them moved, a keyway that ends in a round (its wall is about another axis, so which door does it take?), wedges, seams of three arcs, a seam exactly on the keyway's side before or after the move, a tube with a keyway in its bore, where the inset goes the other way.
7. The looser check in `test_support::origins_stand` still catches a wrong map: what fault does it now let pass that it caught before? PR 12183 changes the same function.
8. The time: a refusal is now tried again without a line of cuts, and again. What does a body that refuses in the end cost against main, on a large one?
9. The rows go red when the code is wrong. Mutate: the translation's sign, the nappe's turn in it, the map dropped, `taken.standing`, the looser check. Which mutants live?
10. Bodies read back from STEP, opened shells, and names in a document through an edit of the wall's thickness that brings the keyway over the seam and back.
11. Structure. Two doors now have a `carried` each and share `line_carried`: is that the simplest form? Is `as_minted` one home of the nappe's turn, or one more?

METHOD. Execute: write probes and mutants, and measure. Check volumes against references that do not come from the code under review. Use your own CARGO_TARGET_DIR outside the checkout, and build only the crates that you need. Do not repeat the whole battery that the body lists: spend the time on what it did not try. Put probes on a branch of your own, which your prompt names, and push it. Your commits carry no Co-Authored-By trailer. About one and a half to two hours is a normal length. Send what you have by then, and say what you did not reach.

ISOLATION. Until you have sent your report, do not fetch, open or read any `shell/review-*` branch, anything under `analysis/`, `docs/opus-first-log/`, `docs/dual-review-log/` or `docs/OPUS-FIRST-LOG.md`, or another session's transcript. If you glimpse any of it, say so in the report. Do not name your own model anywhere, and do not speculate about who or what wrote the code.

THE REPORT, at most 250 lines, sent as one message with the claude-code-remote `send_message` tool to session session_01VyvYnLKk5qkbVKjPSsczhp (load it with ToolSearch if needed), and also committed to your branch as REPORT.md:
- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT.
- MAJOR, MINOR and NOTE findings, each with file and function, the failing input or the argument, DEMONSTRATED (say what you ran and what it gave) or BY-INSPECTION, and a confidence (sure, likely, unsure). A MAJOR is a defect that should block the merge.
- For each claim above: held, fell or not settled, and by what.
- Deviations from what the PR and its tracker rows say: reported or silent.
- The rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- A `## Style` section, as the style brief asks, naming the questions you exercised and the few findings that matter most.
- What you executed, what you did not, start and end time in UTC, and your token totals (input, output, cache write, cache read) summed from your own session transcript under ~/.claude/projects, counting each message id once. Write "missing" if you cannot read them.

Your branch is the one your prompt names.
